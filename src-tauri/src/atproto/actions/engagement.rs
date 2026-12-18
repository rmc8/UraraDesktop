use atrium_api::app::bsky::bookmark::{create_bookmark, delete_bookmark};
use atrium_api::types::string::Cid;

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::{create_subject_record, delete_own_record, validate_post_uri};

/// Like a post, returning the new like record URI.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be created.
pub async fn like_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    create_subject_record(
        agent,
        "app.bsky.feed.like",
        "app.bsky.feed.like",
        post_uri,
        post_cid,
    )
    .await
}

/// Remove the active account's like record.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be deleted.
pub async fn unlike_post(agent: &ViewerAgent, like_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, like_uri, "app.bsky.feed.like").await
}

/// Repost a post, returning the new repost record URI.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be created.
pub async fn repost_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    create_subject_record(
        agent,
        "app.bsky.feed.repost",
        "app.bsky.feed.repost",
        post_uri,
        post_cid,
    )
    .await
}

/// Remove the active account's repost record.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be deleted.
pub async fn unrepost_post(agent: &ViewerAgent, repost_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, repost_uri, "app.bsky.feed.repost").await
}

/// Bookmark a post for the active account.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the bookmark cannot be created.
pub async fn bookmark_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<(), AppError> {
    validate_post_uri(post_uri).map_err(AppError::PostAction)?;
    let cid = post_cid
        .parse::<Cid>()
        .map_err(|_| AppError::PostAction("invalid post CID".into()))?;
    let input = create_bookmark::InputData {
        cid,
        uri: post_uri.to_string(),
    };
    agent
        .create_bookmark(input.into())
        .await
        .map_err(AppError::PostAction)
}

/// Remove a bookmark for the active account.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the bookmark cannot be deleted.
pub async fn unbookmark_post(agent: &ViewerAgent, post_uri: &str) -> Result<(), AppError> {
    validate_post_uri(post_uri).map_err(AppError::PostAction)?;
    let input = delete_bookmark::InputData {
        uri: post_uri.to_string(),
    };
    agent
        .delete_bookmark(input.into())
        .await
        .map_err(AppError::PostAction)
}
