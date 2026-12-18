use atrium_api::com::atproto::repo::create_record;
use atrium_api::types::string::{Datetime, Did, Nsid};
use atrium_api::types::{TryIntoUnknown, Unknown};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::delete_own_record;

const FOLLOW_COLLECTION: &str = "app.bsky.graph.follow";

pub(super) fn build_follow_record(subject: &str) -> Result<Unknown, String> {
    let subject = subject
        .parse::<Did>()
        .map_err(|_| "invalid DID".to_string())?;
    let value = serde_json::json!({
        "$type": FOLLOW_COLLECTION,
        "subject": subject.as_str(),
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Follow an actor, returning the new follow record URI.
///
/// # Errors
///
/// Returns [`AppError::Follow`] when the DID is invalid or the record cannot be
/// created.
pub async fn follow_actor(agent: &ViewerAgent, did: &str) -> Result<String, AppError> {
    let record = build_follow_record(did).map_err(AppError::Follow)?;
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(FOLLOW_COLLECTION.into()).map_err(|error| AppError::Follow(error.into()))?;
    let input = create_record::InputData {
        collection,
        record,
        repo: repo.into(),
        rkey: None,
        swap_commit: None,
        validate: None,
    };
    let output = agent
        .create_record(input.into())
        .await
        .map_err(AppError::Follow)?;
    Ok(output.uri)
}

/// Remove the active account's follow record.
///
/// # Errors
///
/// Returns [`AppError::Follow`] when the record cannot be deleted.
pub async fn unfollow_actor(agent: &ViewerAgent, follow_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, follow_uri, FOLLOW_COLLECTION)
        .await
        .map_err(|error| match error {
            AppError::PostAction(detail) => AppError::Follow(detail),
            other => other,
        })
}
