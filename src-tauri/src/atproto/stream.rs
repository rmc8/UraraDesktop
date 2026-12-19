use std::collections::{HashMap, HashSet};
use std::time::Duration;

use atrium_api::app::bsky::graph::get_follows;
use atrium_api::types::Object;
use futures_util::future::join_all;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

use crate::atproto::moderation::{list_blocks, list_mutes};
use crate::atproto::social;
use crate::atproto::timeline::{self, TimelinePost};
use crate::atproto::viewer::ViewerAgent;

const JETSTREAM_ENDPOINT: &str =
    "wss://jetstream.us-east.bsky.network/xrpc/network.bsky.jetstream.subscribeEvents";
const JETSTREAM_HOST: &str = "jetstream.us-east.bsky.network";
/// Jetstream accepts up to 10,000 DIDs in a filter, but keep the request URL
/// moderate and fall back to filtering the full post stream locally.
const MAX_FILTER_DIDS: usize = 500;
const MAX_FOLLOWS: usize = 10_000;
const GET_POSTS_LIMIT: usize = 25;
const FLUSH_INTERVAL: Duration = Duration::from_millis(400);
const RECONNECT_INITIAL: Duration = Duration::from_secs(1);
const RECONNECT_MAX: Duration = Duration::from_secs(30);
/// Reconnect occasionally so newly followed accounts join the DID filter.
const FOLLOW_REFRESH_INTERVAL: Duration = Duration::from_secs(300);

/// Background task that streams live posts from the accounts the viewer follows.
pub struct StreamControl {
    task: JoinHandle<()>,
}

/// Start the following-feed stream once for the active session.
pub async fn start(app: AppHandle, slot: &Mutex<Option<StreamControl>>, agent: ViewerAgent) {
    let mut guard = slot.lock().await;
    if guard.is_some() {
        return;
    }
    *guard = Some(StreamControl {
        task: tokio::spawn(run(app, agent)),
    });
}

/// Replace any existing stream task with a fresh connection.
pub async fn restart(app: AppHandle, slot: &Mutex<Option<StreamControl>>, agent: ViewerAgent) {
    let mut guard = slot.lock().await;
    if let Some(control) = guard.take() {
        control.task.abort();
    }
    *guard = Some(StreamControl {
        task: tokio::spawn(run(app, agent)),
    });
}

/// Stop the stream if it is running.
pub async fn stop(slot: &Mutex<Option<StreamControl>>) {
    if let Some(control) = slot.lock().await.take() {
        control.task.abort();
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TimelinePostsEvent {
    feed: &'static str,
    posts: Vec<TimelinePost>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TimelineStreamStatusEvent {
    id: &'static str,
    host: &'static str,
    status: &'static str,
    follow_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn emit_status(app: &AppHandle, status: &'static str, follow_count: usize, error: Option<String>) {
    let payload = TimelineStreamStatusEvent {
        id: "jetstream",
        host: JETSTREAM_HOST,
        status,
        follow_count,
        error,
    };
    if let Err(error) = app.emit("timeline-stream-status", payload) {
        eprintln!("timeline stream: failed to emit status: {error}");
    }
}

#[derive(Deserialize)]
struct JetstreamMessage {
    #[serde(rename = "$type")]
    message_type: String,
    payload: Option<JetstreamPayload>,
}

#[derive(Deserialize)]
struct JetstreamPayload {
    did: Option<String>,
    rkey: Option<String>,
    collection: Option<String>,
    operation: Option<String>,
    record: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum StreamEvent {
    Post { uri: String },
    Repost { uri: String, actor: String },
}

async fn run(app: AppHandle, agent: ViewerAgent) {
    let mut backoff = RECONNECT_INITIAL;
    let mut follow_count = 0usize;
    loop {
        emit_status(&app, "connecting", follow_count, None);
        match Box::pin(stream_once(&app, &agent, &mut follow_count)).await {
            Ok(()) => {
                backoff = RECONNECT_INITIAL;
            }
            Err(error) => {
                eprintln!("timeline stream: {error}");
                emit_status(&app, "reconnecting", follow_count, Some(error));
                tokio::time::sleep(backoff).await;
                backoff = backoff.saturating_mul(2).min(RECONNECT_MAX);
            }
        }
    }
}

async fn stream_once(
    app: &AppHandle,
    agent: &ViewerAgent,
    follow_count: &mut usize,
) -> Result<(), String> {
    let followed: HashSet<String> = fetch_followed_dids(agent).await?.into_iter().collect();
    *follow_count = followed.len();
    if followed.is_empty() {
        emit_status(app, "connected", 0, None);
        tokio::time::sleep(Duration::from_secs(60)).await;
        return Ok(());
    }

    let url = build_url(&followed)?;
    let (mut socket, _) = connect_async(url.as_str())
        .await
        .map_err(|error| format!("failed to connect: {error}"))?;
    emit_status(app, "connected", followed.len(), None);

    let mut pending: Vec<StreamEvent> = Vec::new();
    let mut pending_keys = HashSet::new();
    let connected_at = tokio::time::Instant::now();

    loop {
        if connected_at.elapsed() >= FOLLOW_REFRESH_INTERVAL {
            flush_posts(app, agent, &mut pending, &mut pending_keys).await;
            return Ok(());
        }
        match tokio::time::timeout(FLUSH_INTERVAL, socket.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => {
                if let Some(event) = parse_stream_event(text.as_str(), &followed) {
                    let key = match &event {
                        StreamEvent::Post { uri } => format!("post:{uri}"),
                        StreamEvent::Repost { uri, actor } => format!("repost:{actor}:{uri}"),
                    };
                    if pending_keys.insert(key) {
                        pending.push(event);
                    }
                    if pending.len() >= GET_POSTS_LIMIT {
                        flush_posts(app, agent, &mut pending, &mut pending_keys).await;
                    }
                }
            }
            Ok(Some(Ok(Message::Close(_))) | None) => {
                flush_posts(app, agent, &mut pending, &mut pending_keys).await;
                return Err("connection closed".to_string());
            }
            Ok(Some(Ok(Message::Ping(payload)))) => {
                socket
                    .send(Message::Pong(payload))
                    .await
                    .map_err(|error| format!("failed to send pong: {error}"))?;
            }
            Ok(Some(Ok(_))) => {}
            Ok(Some(Err(error))) => {
                flush_posts(app, agent, &mut pending, &mut pending_keys).await;
                return Err(format!("socket error: {error}"));
            }
            Err(_) => {
                if pending.is_empty() {
                    if let Err(error) = socket.flush().await {
                        return Err(format!("failed to flush: {error}"));
                    }
                } else {
                    flush_posts(app, agent, &mut pending, &mut pending_keys).await;
                }
            }
        }
    }
}

async fn fetch_followed_dids(agent: &ViewerAgent) -> Result<Vec<String>, String> {
    let did = agent.did().await.ok_or("not authenticated")?;
    let mut cursor: Option<String> = None;
    let mut dids = Vec::new();

    loop {
        let params = get_follows::ParametersData {
            actor: did.clone().into(),
            cursor: cursor.take(),
            limit: None,
            sort: None,
        };
        let get_follows::OutputData {
            follows,
            cursor: next,
            ..
        } = agent
            .get_follows(params.into())
            .await
            .map_err(|error| format!("failed to load follows: {error}"))?;
        dids.extend(follows.into_iter().map(|profile| {
            let Object { data: profile, .. } = profile;
            profile.did.as_ref().to_string()
        }));
        if dids.len() >= MAX_FOLLOWS {
            dids.truncate(MAX_FOLLOWS);
            break;
        }
        match next {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    dids.sort();
    dids.dedup();
    let muted = list_mutes(agent)
        .await
        .unwrap_or_else(|error| {
            eprintln!("timeline stream: failed to load mutes: {error}");
            Vec::new()
        })
        .into_iter()
        .map(|actor| actor.did);
    let blocked = list_blocks(agent)
        .await
        .unwrap_or_else(|error| {
            eprintln!("timeline stream: failed to load blocks: {error}");
            Vec::new()
        })
        .into_iter()
        .map(|block| block.actor.did);
    Ok(without_moderated_dids(dids, muted, blocked))
}

fn without_moderated_dids(
    followed: Vec<String>,
    muted: impl IntoIterator<Item = String>,
    blocked: impl IntoIterator<Item = String>,
) -> Vec<String> {
    let excluded: HashSet<String> = muted.into_iter().chain(blocked).collect();
    followed
        .into_iter()
        .filter(|did| !excluded.contains(did))
        .collect()
}

fn build_url(followed: &HashSet<String>) -> Result<Url, String> {
    let mut url =
        Url::parse(JETSTREAM_ENDPOINT).map_err(|error| format!("invalid stream URL: {error}"))?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("collections", "app.bsky.feed.post");
        query.append_pair("collections", "app.bsky.feed.repost");
        query.append_pair("kinds", "commit");
        if followed.len() <= MAX_FILTER_DIDS {
            let mut dids: Vec<&String> = followed.iter().collect();
            dids.sort();
            for did in dids {
                query.append_pair("dids", did);
            }
        }
    }
    Ok(url)
}

fn is_valid_post_uri(uri: &str) -> bool {
    uri.len() <= 2048
        && matches!(
            crate::atproto::actions::parse_at_uri(uri),
            Ok((_, collection, _)) if collection.as_str() == "app.bsky.feed.post"
        )
}

fn parse_stream_event(text: &str, followed: &HashSet<String>) -> Option<StreamEvent> {
    let message: JetstreamMessage = serde_json::from_str(text).ok()?;
    if message.message_type != "message" {
        return None;
    }
    let payload = message.payload?;
    if payload.operation.as_deref() != Some("create") {
        return None;
    }
    let did = payload.did?;
    if !followed.contains(&did) {
        return None;
    }
    match payload.collection.as_deref()? {
        "app.bsky.feed.post" => {
            let rkey = payload.rkey?;
            let uri = format!("at://{did}/app.bsky.feed.post/{rkey}");
            is_valid_post_uri(&uri).then_some(StreamEvent::Post { uri })
        }
        "app.bsky.feed.repost" => {
            let record = payload.record?;
            let uri = record
                .get("subject")?
                .get("uri")?
                .as_str()?
                .trim()
                .to_string();
            is_valid_post_uri(&uri).then_some(StreamEvent::Repost { uri, actor: did })
        }
        _ => None,
    }
}

fn order_stream_events(mut items: Vec<StreamEvent>) -> Vec<StreamEvent> {
    // Prefer the original post over a repost of the same URI regardless of the
    // order in which the events arrived in the batch.
    items.sort_by_key(|event| matches!(event, StreamEvent::Repost { .. }));
    let mut seen: HashSet<String> = HashSet::new();
    items.retain(|event| {
        let uri = match event {
            StreamEvent::Post { uri } | StreamEvent::Repost { uri, .. } => uri.as_str(),
        };
        seen.insert(uri.to_string())
    });
    items
}

async fn flush_posts(
    app: &AppHandle,
    agent: &ViewerAgent,
    pending: &mut Vec<StreamEvent>,
    pending_keys: &mut HashSet<String>,
) {
    if pending.is_empty() {
        return;
    }
    let items = order_stream_events(std::mem::take(pending));
    pending_keys.clear();

    let mut by_uri: HashMap<String, TimelinePost> = HashMap::new();
    for chunk in items.chunks(GET_POSTS_LIMIT) {
        let uris: Vec<String> = chunk
            .iter()
            .map(|event| match event {
                StreamEvent::Post { uri } | StreamEvent::Repost { uri, .. } => uri.clone(),
            })
            .collect();
        match timeline::fetch_posts(agent, uris).await {
            Ok(batch) => {
                for post in batch {
                    by_uri.insert(post.id.clone(), post);
                }
            }
            Err(error) => eprintln!("timeline stream: failed to hydrate posts: {error}"),
        }
    }
    if by_uri.is_empty() {
        return;
    }

    let actors: HashSet<&str> = items
        .iter()
        .filter_map(|event| match event {
            StreamEvent::Repost { actor, .. } => Some(actor.as_str()),
            StreamEvent::Post { .. } => None,
        })
        .collect();
    let actor_names: HashMap<String, (String, String)> =
        join_all(actors.into_iter().map(|actor| async {
            let profile = social::fetch_profile(agent, actor).await.ok();
            let (handle, name) = profile.map_or_else(
                || (actor.to_string(), actor.to_string()),
                |profile| {
                    let handle = profile.handle;
                    let name = profile
                        .display_name
                        .filter(|name| !name.trim().is_empty())
                        .unwrap_or_else(|| handle.clone());
                    (handle, name)
                },
            );
            (actor.to_string(), (handle, name))
        }))
        .await
        .into_iter()
        .collect();

    let mut posts = Vec::new();
    for event in items {
        match event {
            StreamEvent::Post { uri } => {
                if let Some(post) = by_uri.remove(&uri) {
                    posts.push(post);
                }
            }
            StreamEvent::Repost { uri, actor } => {
                let Some(mut reposted) = by_uri.remove(&uri) else {
                    continue;
                };
                let (handle, actor_name) = actor_names
                    .get(&actor)
                    .cloned()
                    .unwrap_or_else(|| (actor.clone(), actor.clone()));
                reposted.is_repost = true;
                reposted.reposted_by_did = Some(actor);
                reposted.reposted_by = Some(handle);
                reposted.reposted_by_name = Some(actor_name);
                posts.push(reposted);
            }
        }
    }
    if posts.is_empty() {
        return;
    }

    let payload = TimelinePostsEvent {
        feed: "following",
        posts,
    };
    if let Err(error) = app.emit("timeline-new-posts", payload) {
        eprintln!("timeline stream: failed to emit posts: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn followed() -> HashSet<String> {
        HashSet::from(["did:plc:alice".to_string()])
    }

    #[test]
    fn parses_created_post_from_followed_account() {
        let text = r#"{
            "$type": "message",
            "payload": {
                "$type": "network.bsky.jetstream.subscribeEvents#commit",
                "did": "did:plc:alice",
                "collection": "app.bsky.feed.post",
                "operation": "create",
                "rkey": "3abc"
            }
        }"#;
        assert_eq!(
            parse_stream_event(text, &followed()),
            Some(StreamEvent::Post {
                uri: "at://did:plc:alice/app.bsky.feed.post/3abc".to_string()
            })
        );
    }

    #[test]
    fn parses_repost_from_followed_account() {
        let text = r#"{
            "$type": "message",
            "payload": {
                "$type": "network.bsky.jetstream.subscribeEvents#commit",
                "did": "did:plc:alice",
                "collection": "app.bsky.feed.repost",
                "operation": "create",
                "rkey": "3rep",
                "record": {
                    "subject": {
                        "uri": "at://did:plc:bob/app.bsky.feed.post/3post",
                        "cid": "bafy"
                    }
                }
            }
        }"#;
        assert_eq!(
            parse_stream_event(text, &followed()),
            Some(StreamEvent::Repost {
                uri: "at://did:plc:bob/app.bsky.feed.post/3post".to_string(),
                actor: "did:plc:alice".to_string(),
            })
        );
    }

    #[test]
    fn ignores_other_accounts_operations_and_collections() {
        for text in [
            r#"{"$type":"message","payload":{"did":"did:plc:bob","collection":"app.bsky.feed.post","operation":"create","rkey":"3abc"}}"#,
            r#"{"$type":"message","payload":{"did":"did:plc:alice","collection":"app.bsky.feed.post","operation":"delete","rkey":"3abc"}}"#,
            r#"{"$type":"message","payload":{"did":"did:plc:alice","collection":"app.bsky.feed.like","operation":"create","rkey":"3abc"}}"#,
            r#"{"$type":"message","payload":{"did":"did:plc:alice","collection":"app.bsky.feed.repost","operation":"create","rkey":"3abc"}}"#,
            r#"{"$type":"error","payload":{}}"#,
            r"not json",
        ] {
            assert!(parse_stream_event(text, &followed()).is_none(), "{text}");
        }
    }

    #[test]
    fn builds_filtered_stream_url() {
        let url = build_url(&followed()).unwrap();
        let query: Vec<_> = url.query_pairs().collect();
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "collections" && value == "app.bsky.feed.post")
        );
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "collections" && value == "app.bsky.feed.repost")
        );
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "dids" && value == "did:plc:alice")
        );
    }
    #[test]
    fn excludes_muted_and_blocked_accounts_from_followed_dids() {
        let followed = vec![
            "did:plc:alice".to_string(),
            "did:plc:bob".to_string(),
            "did:plc:carol".to_string(),
        ];
        assert_eq!(
            without_moderated_dids(
                followed,
                ["did:plc:bob".to_string()],
                ["did:plc:carol".to_string()],
            ),
            vec!["did:plc:alice".to_string()]
        );
    }

    #[test]
    fn prefers_post_over_repost_for_the_same_uri() {
        let post_uri = "at://did:plc:bob/app.bsky.feed.post/3post";
        let other_uri = "at://did:plc:dave/app.bsky.feed.post/3other";
        let events = vec![
            StreamEvent::Repost {
                uri: post_uri.to_string(),
                actor: "did:plc:alice".to_string(),
            },
            StreamEvent::Post {
                uri: post_uri.to_string(),
            },
            StreamEvent::Repost {
                uri: post_uri.to_string(),
                actor: "did:plc:carol".to_string(),
            },
            StreamEvent::Post {
                uri: other_uri.to_string(),
            },
        ];

        assert_eq!(
            order_stream_events(events),
            vec![
                StreamEvent::Post {
                    uri: post_uri.to_string(),
                },
                StreamEvent::Post {
                    uri: other_uri.to_string(),
                },
            ]
        );
    }

    #[test]
    fn keeps_only_the_first_repost_per_uri() {
        let uri = "at://did:plc:bob/app.bsky.feed.post/3post";
        let events = vec![
            StreamEvent::Repost {
                uri: uri.to_string(),
                actor: "did:plc:alice".to_string(),
            },
            StreamEvent::Repost {
                uri: uri.to_string(),
                actor: "did:plc:carol".to_string(),
            },
        ];

        assert_eq!(
            order_stream_events(events),
            vec![StreamEvent::Repost {
                uri: uri.to_string(),
                actor: "did:plc:alice".to_string(),
            }]
        );
    }

    #[test]
    fn rejects_repost_subjects_that_are_not_posts() {
        let text = r#"{
            "$type": "message",
            "payload": {
                "$type": "network.bsky.jetstream.subscribeEvents#commit",
                "did": "did:plc:alice",
                "collection": "app.bsky.feed.repost",
                "operation": "create",
                "rkey": "3rep",
                "record": {
                    "subject": {
                        "uri": "at://did:plc:bob/app.bsky.feed.like/3like",
                        "cid": "bafy"
                    }
                }
            }
        }"#;
        assert_eq!(parse_stream_event(text, &followed()), None);
    }
}
