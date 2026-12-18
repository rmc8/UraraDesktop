use std::collections::HashSet;
use std::time::Duration;

use atrium_api::com::atproto::repo::{get_record, list_records};
use atrium_api::types::string::{AtIdentifier, Nsid};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

use crate::atproto::actions::parse_at_uri;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const JETSTREAM_ENDPOINT: &str =
    "wss://jetstream.us-east.bsky.network/xrpc/network.bsky.jetstream.subscribeEvents";
const FLUSH_INTERVAL: Duration = Duration::from_millis(500);
const MAX_BATCH: usize = 50;
const RECONNECT_INITIAL: Duration = Duration::from_secs(1);
const RECONNECT_MAX: Duration = Duration::from_secs(20);

/// A single record returned by the repository explorer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordSummary {
    pub uri: String,
    pub cid: String,
    pub value: serde_json::Value,
}

/// One record lookup result.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordView {
    pub uri: String,
    pub cid: Option<String>,
    pub value: serde_json::Value,
}

/// A page of records from a repository collection.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordPage {
    pub records: Vec<RecordSummary>,
    pub cursor: Option<String>,
}

/// One live Jetstream commit event rendered by the explorer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerEvent {
    pub uri: String,
    pub did: String,
    pub collection: String,
    pub operation: String,
    pub rkey: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_us: Option<u64>,
    pub seq: u64,
}

/// Background task that streams raw Jetstream commits for the explorer.
pub struct ExplorerStreamControl {
    task: JoinHandle<()>,
}

pub async fn start_explorer_stream(
    app: AppHandle,
    slot: &Mutex<Option<ExplorerStreamControl>>,
    collection: Option<String>,
    did: Option<String>,
) {
    stop_explorer_stream(slot).await;
    let collection = collection
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let did = did
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let mut guard = slot.lock().await;
    *guard = Some(ExplorerStreamControl {
        task: tokio::spawn(run_explorer_stream(app, collection, did)),
    });
}

pub async fn stop_explorer_stream(slot: &Mutex<Option<ExplorerStreamControl>>) {
    if let Some(control) = slot.lock().await.take() {
        control.task.abort();
    }
}

async fn run_explorer_stream(app: AppHandle, collection: Option<String>, did: Option<String>) {
    let mut backoff = RECONNECT_INITIAL;
    loop {
        match stream_once(&app, collection.as_deref(), did.as_deref()).await {
            Ok(()) => backoff = RECONNECT_INITIAL,
            Err(error) => eprintln!("explorer stream: {error}"),
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(RECONNECT_MAX);
    }
}

fn build_explorer_url(collection: Option<&str>, did: Option<&str>) -> Result<Url, String> {
    let mut url =
        Url::parse(JETSTREAM_ENDPOINT).map_err(|error| format!("invalid stream URL: {error}"))?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("kinds", "commit");
        match (collection, did) {
            (None, None) => {
                query.append_pair("collections", "app.bsky.feed.post");
            }
            (Some(collection), _) => {
                query.append_pair("collections", collection);
            }
            (None, Some(_)) => {}
        }
        if let Some(did) = did {
            query.append_pair("dids", did);
        }
    }
    Ok(url)
}

#[derive(Deserialize)]
struct JetstreamEnvelope {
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
    time_us: Option<u64>,
    seq: Option<u64>,
}

fn parse_explorer_event(
    text: &str,
    collection_filter: Option<&str>,
    did_filter: Option<&str>,
) -> Option<ExplorerEvent> {
    let envelope: JetstreamEnvelope = serde_json::from_str(text).ok()?;
    if envelope.message_type != "message" {
        return None;
    }
    let payload = envelope.payload?;
    let did = payload.did?;
    if let Some(filter) = did_filter
        && did != filter
    {
        return None;
    }
    let collection = payload.collection?;
    if let Some(filter) = collection_filter
        && collection != filter
    {
        return None;
    }
    let operation = payload.operation?;
    if !matches!(operation.as_str(), "create" | "update" | "delete") {
        return None;
    }
    let rkey = payload.rkey?;
    Some(ExplorerEvent {
        uri: format!("at://{did}/{collection}/{rkey}"),
        did,
        collection,
        operation,
        rkey,
        time_us: payload.time_us,
        seq: payload.seq.unwrap_or(0),
    })
}

async fn stream_once(
    app: &AppHandle,
    collection: Option<&str>,
    did: Option<&str>,
) -> Result<(), String> {
    let url = build_explorer_url(collection, did)?;
    let (mut socket, _) = connect_async(url.as_str())
        .await
        .map_err(|error| format!("failed to connect: {error}"))?;
    let mut pending: Vec<ExplorerEvent> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    loop {
        match tokio::time::timeout(FLUSH_INTERVAL, socket.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => {
                if let Some(event) = parse_explorer_event(text.as_str(), collection, did) {
                    let key = format!("{}:{}", event.uri, event.seq);
                    if seen.insert(key) {
                        pending.push(event);
                    }
                    if pending.len() >= MAX_BATCH {
                        flush_events(app, &mut pending, &mut seen);
                    }
                }
            }
            Ok(Some(Ok(Message::Close(_))) | None) => {
                flush_events(app, &mut pending, &mut seen);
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
                flush_events(app, &mut pending, &mut seen);
                return Err(format!("socket error: {error}"));
            }
            Err(_) => {
                if pending.is_empty() {
                    if let Err(error) = socket.flush().await {
                        return Err(format!("failed to flush: {error}"));
                    }
                } else {
                    flush_events(app, &mut pending, &mut seen);
                }
            }
        }
    }
}

fn flush_events(app: &AppHandle, pending: &mut Vec<ExplorerEvent>, seen: &mut HashSet<String>) {
    if pending.is_empty() {
        return;
    }
    let events = std::mem::take(pending);
    seen.clear();
    if let Err(error) = app.emit("explorer-events", events) {
        eprintln!("explorer stream: failed to emit events: {error}");
    }
}

/// Fetch a single record by AT-URI for the explorer.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the URI is invalid or the request fails.
pub async fn fetch_record(agent: &ViewerAgent, uri: &str) -> Result<RecordView, AppError> {
    let (repo, collection, rkey) = parse_at_uri(uri.trim()).map_err(AppError::Settings)?;
    let params = get_record::ParametersData {
        cid: None,
        collection,
        repo,
        rkey,
    };
    let output = agent
        .get_record(params.into())
        .await
        .map_err(AppError::Settings)?;
    let cid = output
        .cid
        .as_ref()
        .and_then(|cid| serde_json::to_value(cid).ok())
        .and_then(|value| value.as_str().map(str::to_string));
    let value = serde_json::to_value(&output.value)
        .map_err(|error| AppError::Settings(error.to_string()))?;
    Ok(RecordView {
        uri: output.uri,
        cid,
        value,
    })
}

/// List records in a repository collection for the explorer.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the repo or collection is invalid or the
/// request fails.
pub async fn fetch_collection_records(
    agent: &ViewerAgent,
    repo: &str,
    collection: &str,
    cursor: Option<String>,
) -> Result<RecordPage, AppError> {
    let repo = repo
        .trim()
        .parse::<AtIdentifier>()
        .map_err(|_| AppError::Settings("invalid repository".into()))?;
    let collection = collection
        .trim()
        .parse::<Nsid>()
        .map_err(|_| AppError::Settings("invalid collection".into()))?;
    let params = list_records::ParametersData {
        collection,
        cursor,
        limit: None,
        repo,
        reverse: None,
    };
    let output = agent
        .list_records(params.into())
        .await
        .map_err(AppError::Settings)?;
    let mut records = Vec::new();
    for record in output.records {
        let value = serde_json::to_value(&record.data.value)
            .map_err(|error| AppError::Settings(error.to_string()))?;
        let cid = serde_json::to_value(&record.data.cid)
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default();
        records.push(RecordSummary {
            uri: record.data.uri,
            cid,
            value,
        });
    }
    Ok(RecordPage {
        records,
        cursor: output.cursor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_explorer_stream_urls() {
        let default = build_explorer_url(None, None).unwrap();
        let query: Vec<_> = default.query_pairs().collect();
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "collections" && value == "app.bsky.feed.post")
        );

        let filtered =
            build_explorer_url(Some("app.bsky.feed.like"), Some("did:plc:alice")).unwrap();
        let query: Vec<_> = filtered.query_pairs().collect();
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "collections" && value == "app.bsky.feed.like")
        );
        assert!(
            query
                .iter()
                .any(|(key, value)| key == "dids" && value == "did:plc:alice")
        );
        assert!(query.iter().all(|(key, _)| key != "did"));
    }

    #[test]
    fn parses_and_filters_jetstream_events() {
        let text = r#"{
            "$type": "message",
            "payload": {
                "did": "did:plc:alice",
                "collection": "app.bsky.feed.post",
                "operation": "create",
                "rkey": "3abc",
                "time_us": 123,
                "seq": 9
            }
        }"#;
        let event = parse_explorer_event(text, Some("app.bsky.feed.post"), None).unwrap();
        assert_eq!(event.uri, "at://did:plc:alice/app.bsky.feed.post/3abc");
        assert_eq!(event.operation, "create");
        assert_eq!(event.seq, 9);
        assert!(parse_explorer_event(text, Some("app.bsky.feed.like"), None).is_none());
        assert!(
            parse_explorer_event(text, Some("app.bsky.feed.post"), Some("did:plc:bob")).is_none()
        );
        assert!(parse_explorer_event(r#"{"$type":"error","payload":{}}"#, None, None).is_none());
    }
}
