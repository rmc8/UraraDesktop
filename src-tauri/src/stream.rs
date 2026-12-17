use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use atrium_api::app::bsky::graph::get_follows;
use atrium_api::types::Object;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

use crate::auth::ViewerAgent;
use crate::timeline::{self, TimelinePost};

const JETSTREAM_ENDPOINT: &str =
    "wss://jetstream.us-east.bsky.network/xrpc/network.bsky.jetstream.subscribeEvents";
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
pub async fn start(app: AppHandle, slot: &Mutex<Option<StreamControl>>, agent: Arc<ViewerAgent>) {
    let mut guard = slot.lock().await;
    if guard.is_some() {
        return;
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
}

async fn run(app: AppHandle, agent: Arc<ViewerAgent>) {
    let mut backoff = RECONNECT_INITIAL;
    loop {
        match stream_once(&app, &agent).await {
            Ok(()) => backoff = RECONNECT_INITIAL,
            Err(error) => eprintln!("timeline stream: {error}"),
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(RECONNECT_MAX);
    }
}

async fn stream_once(app: &AppHandle, agent: &Arc<ViewerAgent>) -> Result<(), String> {
    let followed: HashSet<String> = fetch_followed_dids(agent).await?.into_iter().collect();
    if followed.is_empty() {
        tokio::time::sleep(Duration::from_secs(60)).await;
        return Ok(());
    }

    let url = build_url(&followed)?;
    let (mut socket, _) = connect_async(url.as_str())
        .await
        .map_err(|error| format!("failed to connect: {error}"))?;

    let mut pending = Vec::new();
    let mut pending_set = HashSet::new();
    let connected_at = tokio::time::Instant::now();

    loop {
        if connected_at.elapsed() >= FOLLOW_REFRESH_INTERVAL {
            flush_posts(app, agent, &mut pending, &mut pending_set).await;
            return Ok(());
        }
        match tokio::time::timeout(FLUSH_INTERVAL, socket.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => {
                if let Some(uri) = parse_new_post(text.as_str(), &followed) {
                    if pending_set.insert(uri.clone()) {
                        pending.push(uri);
                    }
                    if pending.len() >= GET_POSTS_LIMIT {
                        flush_posts(app, agent, &mut pending, &mut pending_set).await;
                    }
                }
            }
            Ok(Some(Ok(Message::Close(_))) | None) => {
                flush_posts(app, agent, &mut pending, &mut pending_set).await;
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
                flush_posts(app, agent, &mut pending, &mut pending_set).await;
                return Err(format!("socket error: {error}"));
            }
            Err(_) => {
                if pending.is_empty() {
                    if let Err(error) = socket.flush().await {
                        return Err(format!("failed to flush: {error}"));
                    }
                } else {
                    flush_posts(app, agent, &mut pending, &mut pending_set).await;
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
        let output = agent
            .api
            .app
            .bsky
            .graph
            .get_follows(params.into())
            .await
            .map_err(|error| format!("failed to load follows: {error}"))?;
        let get_follows::OutputData {
            follows,
            cursor: next,
            ..
        } = output.data;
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
    Ok(dids)
}

fn build_url(followed: &HashSet<String>) -> Result<Url, String> {
    let mut url =
        Url::parse(JETSTREAM_ENDPOINT).map_err(|error| format!("invalid stream URL: {error}"))?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("collections", "app.bsky.feed.post");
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

fn parse_new_post(text: &str, followed: &HashSet<String>) -> Option<String> {
    let message: JetstreamMessage = serde_json::from_str(text).ok()?;
    if message.message_type != "message" {
        return None;
    }
    let payload = message.payload?;
    if payload.collection.as_deref() != Some("app.bsky.feed.post")
        || payload.operation.as_deref() != Some("create")
    {
        return None;
    }
    let did = payload.did?;
    if !followed.contains(&did) {
        return None;
    }
    let rkey = payload.rkey?;
    Some(format!("at://{did}/app.bsky.feed.post/{rkey}"))
}

async fn flush_posts(
    app: &AppHandle,
    agent: &Arc<ViewerAgent>,
    pending: &mut Vec<String>,
    pending_set: &mut HashSet<String>,
) {
    if pending.is_empty() {
        return;
    }
    let uris = std::mem::take(pending);
    pending_set.clear();

    let mut posts = Vec::new();
    for chunk in uris.chunks(GET_POSTS_LIMIT) {
        match timeline::fetch_posts(agent, chunk.to_vec()).await {
            Ok(batch) => posts.extend(batch),
            Err(error) => eprintln!("timeline stream: failed to hydrate posts: {error}"),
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
            parse_new_post(text, &followed()).as_deref(),
            Some("at://did:plc:alice/app.bsky.feed.post/3abc")
        );
    }

    #[test]
    fn ignores_other_accounts_operations_and_collections() {
        for text in [
            r#"{"$type":"message","payload":{"did":"did:plc:bob","collection":"app.bsky.feed.post","operation":"create","rkey":"3abc"}}"#,
            r#"{"$type":"message","payload":{"did":"did:plc:alice","collection":"app.bsky.feed.post","operation":"delete","rkey":"3abc"}}"#,
            r#"{"$type":"message","payload":{"did":"did:plc:alice","collection":"app.bsky.feed.like","operation":"create","rkey":"3abc"}}"#,
            r#"{"$type":"error","payload":{}}"#,
            r"not json",
        ] {
            assert!(parse_new_post(text, &followed()).is_none(), "{text}");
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
                .any(|(key, value)| key == "dids" && value == "did:plc:alice")
        );
    }
}
