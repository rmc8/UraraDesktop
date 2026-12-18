use atrium_api::com::atproto::repo::{create_record, get_record, put_record};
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
const LINK_COLLECTION: &str = "app.bsky.actor.link";
const MAX_PROFILE_LINKS: usize = 10;
const MAX_LINK_TITLE_CHARS: usize = 30;
const MAX_DISPLAY_NAME_CHARS: usize = 64;
const MAX_DESCRIPTION_CHARS: usize = 2560;
const MAX_PRONOUNS_CHARS: usize = 100;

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
    pub pronouns: String,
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
    let pronouns = input.pronouns.trim();
    if pronouns.chars().count() > MAX_PRONOUNS_CHARS {
        return Err(AppError::Profile("pronouns are too long".into()));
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
    if pronouns.is_empty() {
        record.remove("pronouns");
    } else {
        record.insert("pronouns".into(), serde_json::json!(pronouns));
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

/// One profile link supplied by the edit dialog.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileLinkInput {
    #[serde(default)]
    pub uri: Option<String>,
    #[serde(default)]
    pub cid: Option<String>,
    pub url: String,
    #[serde(default)]
    pub title: Option<String>,
}

fn validate_link_url(value: &str) -> Result<String, String> {
    let url = value.trim();
    if url.is_empty()
        || url.len() > 2048
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("invalid profile link URL".into());
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| "profile link URL must use http or https".to_string())?;
    if rest.is_empty() || rest.starts_with('/') {
        return Err("invalid profile link URL".into());
    }
    Ok(url.to_string())
}

fn validate_link_title(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(|title| title.chars().take(MAX_LINK_TITLE_CHARS).collect())
}

/// Replace the active account's profile links, creating and deleting link
/// records as needed.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when the input is invalid or record
/// persistence fails.
pub async fn update_profile_links(
    agent: &ViewerAgent,
    links: &[ProfileLinkInput],
) -> Result<(), AppError> {
    if links.len() > MAX_PROFILE_LINKS {
        return Err(AppError::Profile("too many profile links".into()));
    }
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (collection, rkey, mut record) = load_profile_record(agent, &did).await?;
    let existing: Vec<(String, String)> = record
        .get("links")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let uri = item.get("uri")?.as_str()?.to_string();
                    let cid = item.get("cid")?.as_str()?.to_string();
                    Some((uri, cid))
                })
                .collect()
        })
        .unwrap_or_default();

    let link_collection =
        Nsid::new(LINK_COLLECTION.into()).map_err(|error| AppError::Profile(error.to_string()))?;
    let mut refs: Vec<Value> = Vec::new();
    let mut kept_uris: Vec<String> = Vec::new();
    for link in links {
        let url = validate_link_url(&link.url).map_err(AppError::Profile)?;
        let title = validate_link_title(link.title.as_deref());
        let existing_uri = link
            .uri
            .as_deref()
            .map(str::trim)
            .filter(|uri| existing.iter().any(|(known, _)| known == uri));
        if let Some(uri) = existing_uri {
            let cid = existing
                .iter()
                .find(|(known, _)| known == uri)
                .map(|(_, cid)| cid.clone())
                .or_else(|| link.cid.clone())
                .unwrap_or_default();
            if title.is_some() || link.title.is_none() {
                refs.push(serde_json::json!({"uri": uri, "cid": cid}));
                kept_uris.push(uri.to_string());
                continue;
            }
        }
        let mut link_record = serde_json::Map::new();
        link_record.insert("$type".into(), serde_json::json!(LINK_COLLECTION));
        link_record.insert(
            "createdAt".into(),
            serde_json::json!(atrium_api::types::string::Datetime::now().as_str()),
        );
        link_record.insert("url".into(), serde_json::json!(url));
        if let Some(title) = title {
            link_record.insert("title".into(), serde_json::json!(title));
        }
        let record_value = Value::Object(link_record)
            .try_into_unknown()
            .map_err(|error| AppError::Profile(error.to_string()))?;
        let input = create_record::InputData {
            collection: link_collection.clone(),
            record: record_value,
            repo: did.clone().into(),
            rkey: None,
            swap_commit: None,
            validate: None,
        };
        let output = agent
            .create_record(input.into())
            .await
            .map_err(AppError::Profile)?;
        let cid_value = serde_json::to_value(&output.cid)
            .map_err(|error| AppError::Profile(error.to_string()))?;
        refs.push(serde_json::json!({"uri": output.uri, "cid": cid_value}));
        kept_uris.push(output.uri);
    }

    if refs.is_empty() {
        record.remove("links");
    } else {
        record.insert("links".into(), Value::Array(refs));
    }
    put_profile_record(agent, did, collection, rkey, record).await?;
    for (uri, _) in existing {
        if !kept_uris.contains(&uri) {
            let _ = super::delete_own_record(agent, &uri, LINK_COLLECTION).await;
        }
    }
    Ok(())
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

    #[test]
    fn validates_profile_links() {
        assert_eq!(
            validate_link_url(" https://example.com/path ").unwrap(),
            "https://example.com/path"
        );
        assert!(validate_link_url("http://example.com").is_ok());
        assert!(validate_link_url("javascript:alert(1)").is_err());
        assert!(validate_link_url("https://").is_err());
        assert!(validate_link_url("https://example.com/a b").is_err());
        assert_eq!(
            validate_link_title(Some("  My link  ")),
            Some("My link".into())
        );
        assert_eq!(validate_link_title(Some("   ")), None);
        assert_eq!(
            validate_link_title(Some(&"a".repeat(40)))
                .unwrap()
                .chars()
                .count(),
            30
        );
    }
}
