use atrium_api::com::atproto::repo::{get_record, put_record};
use atrium_api::types::TryIntoUnknown;
use atrium_api::types::string::{Did, Nsid, RecordKey};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::decode_image_data;

const PROFILE_COLLECTION: &str = "app.bsky.actor.profile";
const PROFILE_RKEY: &str = "self";
const POST_COLLECTION: &str = "app.bsky.feed.post";
const MAX_DISPLAY_NAME_CHARS: usize = 64;
const MAX_DESCRIPTION_CHARS: usize = 2560;

/// Image bytes for profile avatar/banner updates.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileImageInput {
    pub data: String,
    pub mime_type: String,
}

/// Profile fields supplied by the frontend edit dialog.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileUpdateInput {
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub avatar: Option<ProfileImageInput>,
    #[serde(default)]
    pub banner: Option<ProfileImageInput>,
    #[serde(default)]
    pub remove_avatar: bool,
    #[serde(default)]
    pub remove_banner: bool,
}

fn parse_pinned_post_rkey(uri: &str, did: &str) -> Result<String, String> {
    let rest = uri.strip_prefix("at://").ok_or("invalid pinned post URI")?;
    let mut parts = rest.split('/');
    let uri_did = parts.next().unwrap_or_default();
    let collection = parts.next().unwrap_or_default();
    let rkey = parts.next().unwrap_or_default();
    if parts.next().is_some() || uri_did != did || collection != POST_COLLECTION || rkey.is_empty()
    {
        return Err("invalid pinned post URI".into());
    }
    Ok(rkey.to_string())
}

fn profile_collection_and_key() -> Result<(Nsid, RecordKey), AppError> {
    let collection = Nsid::new(PROFILE_COLLECTION.into())
        .map_err(|error| AppError::Profile(error.to_string()))?;
    let rkey =
        RecordKey::new(PROFILE_RKEY.into()).map_err(|error| AppError::Profile(error.into()))?;
    Ok((collection, rkey))
}

async fn load_profile_record(
    agent: &ViewerAgent,
    did: &Did,
) -> Result<(Nsid, RecordKey, Map<String, Value>), AppError> {
    let (collection, rkey) = profile_collection_and_key()?;
    let existing = match agent
        .get_record(
            get_record::ParametersData {
                cid: None,
                collection: collection.clone(),
                repo: did.clone().into(),
                rkey: rkey.clone(),
            }
            .into(),
        )
        .await
    {
        Ok(output) => serde_json::to_value(&output.value)
            .map_err(|error| AppError::Profile(error.to_string()))?,
        Err(error)
            if error.contains("RecordNotFound") || error.contains("Could not locate record") =>
        {
            Value::Object(Map::new())
        }
        Err(error) => return Err(AppError::Profile(error)),
    };
    let mut record = existing.as_object().cloned().unwrap_or_default();
    record.insert("$type".into(), serde_json::json!(PROFILE_COLLECTION));
    Ok((collection, rkey, record))
}

async fn put_profile_record(
    agent: &ViewerAgent,
    did: Did,
    collection: Nsid,
    rkey: RecordKey,
    record: Map<String, Value>,
) -> Result<(), AppError> {
    let record = Value::Object(record)
        .try_into_unknown()
        .map_err(|error| AppError::Profile(error.to_string()))?;
    let put_input = put_record::InputData {
        collection,
        record,
        repo: did.into(),
        rkey,
        swap_commit: None,
        swap_record: None,
        validate: None,
    };
    agent
        .put_record(put_input.into())
        .await
        .map(|_| ())
        .map_err(AppError::Profile)
}

async fn upload_profile_image(
    agent: &ViewerAgent,
    image: &ProfileImageInput,
) -> Result<serde_json::Value, AppError> {
    let bytes = decode_image_data(&image.data, &image.mime_type).map_err(AppError::Profile)?;
    let blob = agent.upload_blob(bytes).await.map_err(AppError::Profile)?;
    serde_json::to_value(&blob).map_err(|error| AppError::Profile(error.to_string()))
}

/// Update the active account's profile record, preserving unrelated fields.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when validation, image upload, or record
/// persistence fails.
pub async fn update_profile(
    agent: &ViewerAgent,
    input: &ProfileUpdateInput,
) -> Result<(), AppError> {
    let display_name = input.display_name.trim();
    if display_name.chars().count() > MAX_DISPLAY_NAME_CHARS {
        return Err(AppError::Profile("display name is too long".into()));
    }
    let description = input.description.trim();
    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(AppError::Profile("description is too long".into()));
    }
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (collection, rkey, mut record) = load_profile_record(agent, &did).await?;
    if display_name.is_empty() {
        record.remove("displayName");
    } else {
        record.insert("displayName".into(), serde_json::json!(display_name));
    }
    if description.is_empty() {
        record.remove("description");
    } else {
        record.insert("description".into(), serde_json::json!(description));
    }
    if input.remove_avatar {
        record.remove("avatar");
    } else if let Some(image) = &input.avatar {
        record.insert("avatar".into(), upload_profile_image(agent, image).await?);
    }
    if input.remove_banner {
        record.remove("banner");
    } else if let Some(image) = &input.banner {
        record.insert("banner".into(), upload_profile_image(agent, image).await?);
    }
    put_profile_record(agent, did, collection, rkey, record).await
}

/// Pin a post to the active account's profile, or clear the pinned post.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when the URI is invalid, the post cannot be
/// found, or record persistence fails.
pub async fn set_pinned_post(
    agent: &ViewerAgent,
    uri: Option<&str>,
) -> Result<Option<String>, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let did_str = did.as_ref().to_string();
    let (collection, rkey, mut record) = load_profile_record(agent, &did).await?;
    let pinned = match uri.map(str::trim).filter(|value| !value.is_empty()) {
        Some(uri) => {
            let post_rkey = parse_pinned_post_rkey(uri, &did_str).map_err(AppError::Profile)?;
            let post_collection = Nsid::new(POST_COLLECTION.into())
                .map_err(|error| AppError::Profile(error.to_string()))?;
            let post_key =
                RecordKey::new(post_rkey).map_err(|error| AppError::Profile(error.into()))?;
            let post = agent
                .get_record(
                    get_record::ParametersData {
                        cid: None,
                        collection: post_collection,
                        repo: did.clone().into(),
                        rkey: post_key,
                    }
                    .into(),
                )
                .await
                .map_err(AppError::Profile)?;
            let cid = post
                .cid
                .as_ref()
                .ok_or_else(|| AppError::Profile("pinned post is missing a content id".into()))?;
            let cid_value =
                serde_json::to_value(cid).map_err(|error| AppError::Profile(error.to_string()))?;
            record.insert(
                "pinnedPost".into(),
                serde_json::json!({"uri": uri, "cid": cid_value}),
            );
            Some(uri.to_string())
        }
        None => {
            record.remove("pinnedPost");
            None
        }
    };
    put_profile_record(agent, did, collection, rkey, record).await?;
    Ok(pinned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pinned_post_uris() {
        let did = "did:plc:alice";
        assert_eq!(
            parse_pinned_post_rkey("at://did:plc:alice/app.bsky.feed.post/abc", did).unwrap(),
            "abc"
        );
        assert!(parse_pinned_post_rkey("https://example.com/x", did).is_err());
        assert!(parse_pinned_post_rkey("at://did:plc:bob/app.bsky.feed.post/abc", did).is_err());
        assert!(parse_pinned_post_rkey("at://did:plc:alice/app.bsky.feed.like/abc", did).is_err());
        assert!(parse_pinned_post_rkey("at://did:plc:alice/app.bsky.feed.post/", did).is_err());
    }
}
