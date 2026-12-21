use atrium_api::com::atproto::repo::{create_record, delete_record};
use atrium_api::types::string::{AtIdentifier, Cid, Datetime, Did, Nsid, RecordKey};
use atrium_api::types::{TryIntoUnknown, Unknown};
use base64::Engine as _;

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const POST_COLLECTION: &str = "app.bsky.feed.post";
const MAX_POST_IMAGES: usize = 4;
const MAX_IMAGE_BYTES: usize = 1_000_000;
const MAX_IMAGE_ALT_CHARS: usize = 1000;
const ALLOWED_IMAGE_MIME_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];

mod engagement;
mod follow;
mod lists;
mod post;
mod profile;
mod standard_site;
#[cfg(test)]
mod tests;

pub use engagement::{
    bookmark_post, like_post, repost_post, unbookmark_post, unlike_post, unrepost_post,
};
pub use follow::{follow_actor, unfollow_actor};
pub use lists::{
    add_list_member, create_list, delete_list, fetch_list_members, remove_list_member, update_list,
};
pub use post::{
    CreatedPost, LinkCardPreview, PollInput, PostEditTarget, PostExternalInput, PostGates,
    PostImageInput, PostReference, PostVideoInput, create_post, delete_post, edit_post,
    fetch_link_card, fetch_post_edit_target, fetch_post_gates, update_post_gates,
};
pub use profile::{
    ProfileLinkInput, ProfileUpdateInput, set_pinned_post, update_profile, update_profile_links,
};
pub use standard_site::toggle_standard_site_reaction;

pub(crate) fn parse_at_uri(uri: &str) -> Result<(AtIdentifier, Nsid, RecordKey), String> {
    let rest = uri.strip_prefix("at://").ok_or("invalid AT URI")?;
    if rest.len() > 2048 || rest.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("invalid AT URI".into());
    }
    let mut parts = rest.split('/');
    let repo = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<AtIdentifier>()
        .map_err(|_| "invalid AT URI authority".to_string())?;
    let collection = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<Nsid>()
        .map_err(|_| "invalid AT URI collection".to_string())?;
    let rkey = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<RecordKey>()
        .map_err(|_| "invalid AT URI record key".to_string())?;
    if parts.next().is_some() {
        return Err("invalid AT URI".into());
    }
    Ok((repo, collection, rkey))
}

fn validate_post_uri(uri: &str) -> Result<(), String> {
    let (_, collection, _) = parse_at_uri(uri)?;
    if collection.as_str() != POST_COLLECTION {
        return Err("unsupported record collection".into());
    }
    Ok(())
}

fn build_subject_record(
    record_type: &str,
    post_uri: &str,
    post_cid: &str,
) -> Result<Unknown, String> {
    validate_post_uri(post_uri)?;
    post_cid
        .parse::<Cid>()
        .map_err(|_| "invalid post CID".to_string())?;
    let value = serde_json::json!({
        "$type": record_type,
        "subject": {
            "uri": post_uri,
            "cid": post_cid,
        },
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

fn own_record_target(
    record_uri: &str,
    expected_collection: &str,
    did: &Did,
) -> Result<(Nsid, RecordKey), String> {
    let (repo, collection, rkey) = parse_at_uri(record_uri)?;
    if repo.as_ref() != did.as_str() {
        return Err("record does not belong to the active account".into());
    }
    if collection.as_str() != expected_collection {
        return Err("unexpected record collection".into());
    }
    Ok((collection, rkey))
}

async fn create_subject_record(
    agent: &ViewerAgent,
    collection: &str,
    record_type: &str,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let record =
        build_subject_record(record_type, post_uri, post_cid).map_err(AppError::PostAction)?;
    let collection =
        Nsid::new(collection.into()).map_err(|error| AppError::PostAction(error.into()))?;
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
        .map_err(AppError::PostAction)?;
    Ok(output.uri)
}

async fn delete_own_record(
    agent: &ViewerAgent,
    record_uri: &str,
    expected_collection: &str,
) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (collection, rkey) =
        own_record_target(record_uri, expected_collection, &did).map_err(AppError::PostAction)?;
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
        .map_err(AppError::PostAction)
}

fn matches_image_signature(bytes: &[u8], mime: &str) -> bool {
    match mime {
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "image/png" => bytes.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
        "image/webp" => bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP",
        _ => false,
    }
}

fn decode_image_data(data: &str, mime_type: &str) -> Result<Vec<u8>, String> {
    let mime = mime_type.trim().to_ascii_lowercase();
    if !ALLOWED_IMAGE_MIME_TYPES.contains(&mime.as_str()) {
        return Err("unsupported image type".into());
    }
    let encoded = data.rsplit(',').next().unwrap_or_default().trim();
    if encoded.is_empty() {
        return Err("image data is empty".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "invalid image data".to_string())?;
    if bytes.is_empty() {
        return Err("image data is empty".into());
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("image is too large".into());
    }
    if !matches_image_signature(&bytes, &mime) {
        return Err("invalid image data".into());
    }
    Ok(bytes)
}
