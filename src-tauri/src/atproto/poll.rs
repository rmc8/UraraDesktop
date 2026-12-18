use atrium_api::com::atproto::repo::{create_record, delete_record};
use atrium_api::types::string::{Cid, Datetime, Nsid};
use atrium_api::types::{TryIntoUnknown, Unknown};
use atrium_api::xrpc::http::Method;
use atrium_api::xrpc::{OutputDataOrBytes, XrpcClient, XrpcRequest};
use atrium_xrpc_client::reqwest::ReqwestClient;
use serde::{Deserialize, Serialize};

use crate::atproto::actions::parse_at_uri;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const POLL_API_BASE: &str = "https://poll.tokimeki.tech";
const POLL_COLLECTION: &str = "tech.tokimeki.poll.poll";
const VOTE_COLLECTION: &str = "tech.tokimeki.poll.vote";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollAuthor {
    #[serde(default)]
    pub did: String,
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollRecordView {
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub cid: String,
    #[serde(default)]
    pub author: Option<PollAuthor>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub ends_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollOptionView {
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokimekiPoll {
    pub poll: PollRecordView,
    #[serde(default)]
    pub options: Vec<PollOptionView>,
    #[serde(default)]
    pub total_votes: i64,
    #[serde(default)]
    pub is_ended: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_vote: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_vote_uri: Option<String>,
}

#[derive(Serialize)]
struct GetPollParameters<'a> {
    uri: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    viewer: Option<&'a str>,
}

fn validate_poll_uri(uri: &str) -> Result<(), String> {
    let (_, collection, _) = parse_at_uri(uri)?;
    if collection.as_str() != POLL_COLLECTION {
        return Err("unsupported poll URI".into());
    }
    Ok(())
}

fn build_vote_record(
    poll_uri: &str,
    poll_cid: &str,
    option_index: usize,
) -> Result<Unknown, String> {
    validate_poll_uri(poll_uri)?;
    poll_cid
        .parse::<Cid>()
        .map_err(|_| "invalid poll CID".to_string())?;
    if option_index > 3 {
        return Err("invalid poll option".into());
    }
    let value = serde_json::json!({
        "$type": VOTE_COLLECTION,
        "poll": {
            "uri": poll_uri,
            "cid": poll_cid,
        },
        "optionIndex": option_index,
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Fetch a TOKIMEKI Poll view, including the active viewer's vote when present.
///
/// # Errors
///
/// Returns [`AppError::Poll`] when the URI is invalid or the poll request fails.
pub async fn fetch_poll(poll_uri: &str, viewer: Option<&str>) -> Result<TokimekiPoll, AppError> {
    validate_poll_uri(poll_uri).map_err(AppError::Poll)?;
    let client = ReqwestClient::new(POLL_API_BASE);
    let request = XrpcRequest {
        method: Method::GET,
        nsid: "tech.tokimeki.poll.getPoll".into(),
        parameters: Some(GetPollParameters {
            uri: poll_uri,
            viewer,
        }),
        input: None,
        encoding: None,
    };
    let output = client
        .send_xrpc::<GetPollParameters<'_>, (), TokimekiPoll, serde_json::Value>(&request)
        .await
        .map_err(|error| AppError::Poll(error.to_string()))?;
    match output {
        OutputDataOrBytes::Data(poll) => Ok(poll),
        OutputDataOrBytes::Bytes(_) => Err(AppError::Poll("unexpected poll response".into())),
    }
}

/// Create the active account's vote record for a poll option.
///
/// # Errors
///
/// Returns [`AppError::Poll`] when the poll or option is invalid or the record
/// cannot be created.
pub async fn vote(
    agent: &ViewerAgent,
    poll_uri: &str,
    poll_cid: &str,
    option_index: usize,
) -> Result<String, AppError> {
    let record = build_vote_record(poll_uri, poll_cid, option_index).map_err(AppError::Poll)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(VOTE_COLLECTION.into()).map_err(|error| AppError::Poll(error.into()))?;
    let input = create_record::InputData {
        collection,
        record,
        repo: did.into(),
        rkey: None,
        swap_commit: None,
        validate: None,
    };
    let output = agent
        .create_record(input.into())
        .await
        .map_err(AppError::Poll)?;
    Ok(output.uri)
}

/// Delete the active account's vote record.
///
/// # Errors
///
/// Returns [`AppError::Poll`] when the URI is not an owned vote record or the
/// deletion fails.
pub async fn unvote(agent: &ViewerAgent, vote_uri: &str) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, rkey) = parse_at_uri(vote_uri).map_err(AppError::Poll)?;
    if repo.as_ref() != did.as_str() || collection.as_str() != VOTE_COLLECTION {
        return Err(AppError::Poll("unexpected vote record".into()));
    }
    let input = delete_record::InputData {
        collection,
        repo: did.into(),
        rkey,
        swap_commit: None,
        swap_record: None,
    };
    agent
        .delete_record(input.into())
        .await
        .map_err(AppError::Poll)
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLL_URI: &str = "at://did:plc:alice/tech.tokimeki.poll.poll/3kabc";
    const POLL_CID: &str = "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku";

    #[test]
    fn validates_poll_and_vote_uris() {
        assert!(validate_poll_uri(POLL_URI).is_ok());
        assert!(validate_poll_uri("at://did:plc:alice/site.standard.document/1").is_err());
        assert!(validate_poll_uri("https://poll.tokimeki.tech/p/a/b").is_err());
    }

    #[test]
    fn builds_vote_records_with_poll_ref_and_option() {
        let record = build_vote_record(POLL_URI, POLL_CID, 2).unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "tech.tokimeki.poll.vote");
        assert_eq!(json["poll"]["uri"], POLL_URI);
        assert_eq!(json["poll"]["cid"], POLL_CID);
        assert_eq!(json["optionIndex"], 2);
        assert!(json["createdAt"].is_string());

        assert!(build_vote_record(POLL_URI, POLL_CID, 4).is_err());
        assert!(build_vote_record(POLL_URI, "not-a-cid", 0).is_err());
        assert!(
            build_vote_record("at://did:plc:alice/site.standard.document/1", POLL_CID, 0).is_err()
        );
    }

    #[test]
    fn deserializes_poll_responses() {
        let poll: TokimekiPoll = serde_json::from_value(serde_json::json!({
            "poll": {
                "uri": POLL_URI,
                "cid": POLL_CID,
                "author": {
                    "did": "did:plc:alice",
                    "handle": "alice.test",
                    "displayName": "Alice"
                },
                "options": ["One", "Two"],
                "createdAt": "2026-01-01T00:00:00.000Z",
                "endsAt": "2026-01-02T00:00:00.000Z"
            },
            "options": [
                { "index": 0, "text": "One", "count": 2 },
                { "index": 1, "text": "Two", "count": 1 }
            ],
            "totalVotes": 3,
            "isEnded": false,
            "myVote": 1,
            "myVoteUri": "at://did:plc:me/tech.tokimeki.poll.vote/v1"
        }))
        .unwrap();
        assert_eq!(poll.total_votes, 3);
        assert_eq!(poll.my_vote, Some(1));
        assert_eq!(poll.options.len(), 2);
        assert_eq!(poll.poll.options, vec!["One", "Two"]);
        let author = poll.poll.author.unwrap();
        assert_eq!(author.handle, "alice.test");
    }
}
