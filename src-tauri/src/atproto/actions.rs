use atrium_api::app::bsky::bookmark::{create_bookmark, delete_bookmark};
use atrium_api::com::atproto::repo::{create_record, delete_record, get_record, put_record};
use atrium_api::types::string::{AtIdentifier, Cid, Datetime, Did, Nsid, RecordKey};
use atrium_api::types::{TryIntoUnknown, Unknown};
use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const POST_COLLECTION: &str = "app.bsky.feed.post";
const PROFILE_COLLECTION: &str = "app.bsky.actor.profile";
const PROFILE_RKEY: &str = "self";
const MAX_DISPLAY_NAME_CHARS: usize = 64;
const MAX_DESCRIPTION_CHARS: usize = 2560;
const MAX_POST_IMAGES: usize = 4;
const MAX_IMAGE_BYTES: usize = 1_000_000;
const MAX_IMAGE_ALT_CHARS: usize = 1000;
const ALLOWED_IMAGE_MIME_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];
const FOLLOW_COLLECTION: &str = "app.bsky.graph.follow";
const STANDARD_DOCUMENT_COLLECTION: &str = "site.standard.document";
const STANDARD_PUBLICATION_COLLECTION: &str = "site.standard.publication";
const STANDARD_RECOMMEND_COLLECTION: &str = "site.standard.graph.recommend";
const STANDARD_SUBSCRIPTION_COLLECTION: &str = "site.standard.graph.subscription";

/// Strong reference to a post supplied by the frontend.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostReference {
    pub uri: String,
    pub cid: String,
}

/// Result of creating a post, used by the composer to chain thread posts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedPost {
    pub uri: String,
    pub cid: String,
}

/// Image attachment supplied by the frontend as base64-encoded bytes.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostImageInput {
    pub data: String,
    #[serde(default)]
    pub alt: String,
    pub mime_type: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
}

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

#[derive(Debug, Clone)]
struct UploadedImage {
    blob: serde_json::Value,
    alt: String,
    width: Option<u32>,
    height: Option<u32>,
}

enum FacetCandidate {
    Link {
        start: usize,
        end: usize,
        uri: String,
    },
    Mention {
        start: usize,
        end: usize,
        handle: String,
    },
    Tag {
        start: usize,
        end: usize,
        tag: String,
    },
}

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

fn standard_site_graph_collection(publication: bool) -> &'static str {
    if publication {
        STANDARD_SUBSCRIPTION_COLLECTION
    } else {
        STANDARD_RECOMMEND_COLLECTION
    }
}

fn build_standard_site_record(publication: bool, subject_uri: &str) -> Result<Unknown, String> {
    let expected_collection = if publication {
        STANDARD_PUBLICATION_COLLECTION
    } else {
        STANDARD_DOCUMENT_COLLECTION
    };
    let (_, collection, _) = parse_at_uri(subject_uri)?;
    if collection.as_str() != expected_collection {
        return Err("unexpected Standard.site subject".into());
    }
    let collection = standard_site_graph_collection(publication);
    let value = if publication {
        serde_json::json!({
            "$type": collection,
            "publication": subject_uri,
            "createdAt": Datetime::now().as_str(),
        })
    } else {
        serde_json::json!({
            "$type": collection,
            "document": subject_uri,
            "createdAt": Datetime::now().as_str(),
        })
    };
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Toggle the active account's Standard.site recommend or subscription record.
///
/// Passing an existing record URI removes it and returns `None`; otherwise a
/// new record is created for the subject and its URI is returned.
///
/// # Errors
///
/// Returns [`AppError::StandardSite`] when the subject is invalid or the record
/// cannot be created or deleted.
pub async fn toggle_standard_site_reaction(
    agent: &ViewerAgent,
    subject_uri: &str,
    publication: bool,
    current_uri: Option<&str>,
) -> Result<Option<String>, AppError> {
    let collection = standard_site_graph_collection(publication);
    if let Some(uri) = current_uri {
        delete_own_record(agent, uri, collection)
            .await
            .map_err(|error| match error {
                AppError::PostAction(detail) => AppError::StandardSite(detail),
                other => other,
            })?;
        return Ok(None);
    }
    let record =
        build_standard_site_record(publication, subject_uri).map_err(AppError::StandardSite)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(collection.into()).map_err(|error| AppError::StandardSite(error.into()))?;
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
        .map_err(AppError::StandardSite)?;
    Ok(Some(output.uri))
}

fn build_follow_record(subject: &str) -> Result<Unknown, String> {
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

fn scan_url(rest: &str, start: usize) -> Option<(usize, String)> {
    let mut end = start;
    for (offset, ch) in rest.char_indices() {
        if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '`') {
            break;
        }
        end = start + offset + ch.len_utf8();
    }
    while end > start {
        let Some(ch) = rest[..end - start].chars().next_back() else {
            break;
        };
        if matches!(ch, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}') {
            end -= ch.len_utf8();
        } else {
            break;
        }
    }
    let uri = rest[..end - start].to_owned();
    (uri.len() > 7).then_some((end, uri))
}

fn scan_mention(rest: &str, start: usize) -> Option<(usize, String)> {
    let mut end = start + 1;
    for (offset, ch) in rest[1..].char_indices() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
            end = start + 1 + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    let handle = rest[1..end - start].trim_end_matches('.');
    let end = start + 1 + handle.len();
    let valid = handle.len() >= 3
        && handle.contains('.')
        && !handle.starts_with('.')
        && !handle.contains("..");
    valid.then(|| (end, handle.to_owned()))
}

fn can_start_tag(text: &str, index: usize) -> bool {
    match text[..index].chars().next_back() {
        None => true,
        Some(ch) => !(ch.is_alphanumeric() || matches!(ch, '_' | '#' | '@')),
    }
}

fn scan_tag(rest: &str, start: usize) -> Option<(usize, String)> {
    let mut end = start + 1;
    for (offset, ch) in rest[1..].char_indices() {
        if ch.is_whitespace()
            || matches!(
                ch,
                '.' | ','
                    | '!'
                    | '?'
                    | ';'
                    | ':'
                    | '/'
                    | '\\'
                    | '('
                    | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | '<'
                    | '>'
                    | '"'
                    | '\''
                    | '#'
                    | '@'
            )
        {
            break;
        }
        end = start + 1 + offset + ch.len_utf8();
    }
    let tag = &rest[1..end - start];
    (!tag.is_empty()).then(|| (end, tag.to_owned()))
}

fn find_facets(text: &str) -> Vec<FacetCandidate> {
    let mut facets = Vec::new();
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if (rest.starts_with("https://") || rest.starts_with("http://"))
            && let Some((end, uri)) = scan_url(rest, index)
        {
            facets.push(FacetCandidate::Link {
                start: index,
                end,
                uri,
            });
            index = end;
            continue;
        }
        if ch == '@'
            && let Some((end, handle)) = scan_mention(rest, index)
        {
            facets.push(FacetCandidate::Mention {
                start: index,
                end,
                handle,
            });
            index = end;
            continue;
        }
        if ch == '#'
            && can_start_tag(text, index)
            && let Some((end, tag)) = scan_tag(rest, index)
        {
            facets.push(FacetCandidate::Tag {
                start: index,
                end,
                tag,
            });
            index = end;
            continue;
        }
        index += ch.len_utf8();
    }
    facets
}

async fn build_facets(agent: &ViewerAgent, text: &str) -> Vec<serde_json::Value> {
    let mut facets = Vec::new();
    for candidate in find_facets(text) {
        let value = match candidate {
            FacetCandidate::Link { start, end, uri } => serde_json::json!({
                "index": { "byteStart": start, "byteEnd": end },
                "features": [{ "$type": "app.bsky.richtext.facet#link", "uri": uri }],
            }),
            FacetCandidate::Tag { start, end, tag } => serde_json::json!({
                "index": { "byteStart": start, "byteEnd": end },
                "features": [{ "$type": "app.bsky.richtext.facet#tag", "tag": tag }],
            }),
            FacetCandidate::Mention { start, end, handle } => {
                let Ok(did) = agent.resolve_handle(&handle).await else {
                    continue;
                };
                serde_json::json!({
                    "index": { "byteStart": start, "byteEnd": end },
                    "features": [{ "$type": "app.bsky.richtext.facet#mention", "did": did.as_str() }],
                })
            }
        };
        facets.push(value);
    }
    facets
}

fn validate_post_ref(reference: &PostReference) -> Result<serde_json::Value, String> {
    validate_post_uri(&reference.uri)?;
    reference
        .cid
        .parse::<Cid>()
        .map_err(|_| "invalid post CID".to_string())?;
    Ok(serde_json::json!({
        "uri": reference.uri,
        "cid": reference.cid,
    }))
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
    Ok(bytes)
}

fn decode_image(image: &PostImageInput) -> Result<Vec<u8>, String> {
    if image.alt.trim().chars().count() > MAX_IMAGE_ALT_CHARS {
        return Err("image alt text is too long".into());
    }
    decode_image_data(&image.data, &image.mime_type)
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
    let collection = Nsid::new(PROFILE_COLLECTION.into())
        .map_err(|error| AppError::Profile(error.to_string()))?;
    let rkey =
        RecordKey::new(PROFILE_RKEY.into()).map_err(|error| AppError::Profile(error.into()))?;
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
            serde_json::json!({})
        }
        Err(error) => return Err(AppError::Profile(error)),
    };
    let mut record = existing.as_object().cloned().unwrap_or_default();
    record.insert("$type".into(), serde_json::json!(PROFILE_COLLECTION));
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
    let record = serde_json::Value::Object(record)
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

async fn upload_post_images(
    agent: &ViewerAgent,
    images: &[PostImageInput],
) -> Result<Vec<UploadedImage>, AppError> {
    if images.len() > MAX_POST_IMAGES {
        return Err(AppError::Compose("too many images".into()));
    }
    let decoded = images
        .iter()
        .map(|image| decode_image(image).map(|bytes| (bytes, image)))
        .collect::<Result<Vec<_>, _>>()
        .map_err(AppError::Compose)?;
    let mut uploaded = Vec::with_capacity(decoded.len());
    for (bytes, image) in decoded {
        let blob = agent.upload_blob(bytes).await.map_err(AppError::Compose)?;
        let blob =
            serde_json::to_value(&blob).map_err(|error| AppError::Compose(error.to_string()))?;
        uploaded.push(UploadedImage {
            blob,
            alt: image.alt.trim().to_owned(),
            width: image.width.filter(|width| *width > 0),
            height: image.height.filter(|height| *height > 0),
        });
    }
    Ok(uploaded)
}

fn build_images_embed(images: &[UploadedImage]) -> serde_json::Value {
    let items = images
        .iter()
        .map(|image| {
            let mut item = serde_json::json!({
                "alt": image.alt,
                "image": image.blob,
            });
            if let (Some(width), Some(height)) = (image.width, image.height) {
                item["aspectRatio"] = serde_json::json!({
                    "width": width,
                    "height": height,
                });
            }
            item
        })
        .collect::<Vec<_>>();
    serde_json::json!({
        "$type": "app.bsky.embed.images",
        "images": items,
    })
}

fn build_post_record(
    text: &str,
    reply_root: Option<&PostReference>,
    reply_parent: Option<&PostReference>,
    quote: Option<&PostReference>,
    facets: Vec<serde_json::Value>,
    images: &[UploadedImage],
) -> Result<Unknown, String> {
    if images.len() > MAX_POST_IMAGES {
        return Err("too many images".into());
    }
    if text.is_empty() && quote.is_none() && images.is_empty() {
        return Err("post text is empty".into());
    }
    if text.chars().count() > 3000 {
        return Err("post text is too long".into());
    }
    let mut record = serde_json::json!({
        "$type": POST_COLLECTION,
        "text": text,
        "createdAt": Datetime::now().as_str(),
        "via": "Urara Desktop",
    });
    if !facets.is_empty() {
        record["facets"] = serde_json::Value::Array(facets);
    }
    match (reply_root, reply_parent) {
        (Some(root), Some(parent)) => {
            record["reply"] = serde_json::json!({
                "root": validate_post_ref(root)?,
                "parent": validate_post_ref(parent)?,
            });
        }
        (None, None) => {}
        _ => return Err("reply requires both root and parent".into()),
    }
    match (quote, images.is_empty()) {
        (Some(quote), true) => {
            record["embed"] = serde_json::json!({
                "$type": "app.bsky.embed.record",
                "record": validate_post_ref(quote)?,
            });
        }
        (Some(quote), false) => {
            record["embed"] = serde_json::json!({
                "$type": "app.bsky.embed.recordWithMedia",
                "record": {
                    "$type": "app.bsky.embed.record",
                    "record": validate_post_ref(quote)?,
                },
                "media": build_images_embed(images),
            });
        }
        (None, false) => {
            record["embed"] = build_images_embed(images);
        }
        (None, true) => {}
    }
    record.try_into_unknown().map_err(|error| error.to_string())
}

/// Create a new post, reply, or quote for the active account.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when validation, image upload, or record
/// creation fails.
pub async fn create_post(
    agent: &ViewerAgent,
    text: &str,
    reply_root: Option<&PostReference>,
    reply_parent: Option<&PostReference>,
    quote: Option<&PostReference>,
    images: &[PostImageInput],
) -> Result<CreatedPost, AppError> {
    let text = text.trim();
    if images.len() > MAX_POST_IMAGES {
        return Err(AppError::Compose("too many images".into()));
    }
    if text.is_empty() && quote.is_none() && images.is_empty() {
        return Err(AppError::Compose("post text is empty".into()));
    }
    if text.chars().count() > 3000 {
        return Err(AppError::Compose("post text is too long".into()));
    }
    let uploaded = upload_post_images(agent, images).await?;
    let facets = build_facets(agent, text).await;
    let record = build_post_record(text, reply_root, reply_parent, quote, facets, &uploaded)
        .map_err(AppError::Compose)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(POST_COLLECTION.into()).map_err(|error| AppError::Compose(error.into()))?;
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
        .map_err(AppError::Compose)?;
    Ok(CreatedPost {
        uri: output.uri,
        cid: output.cid.as_ref().to_string(),
    })
}

/// Delete one of the active account's posts.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be deleted.
pub async fn delete_post(agent: &ViewerAgent, post_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, post_uri, POST_COLLECTION).await
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST_URI: &str = "at://did:plc:alice/app.bsky.feed.post/abc";
    const POST_CID: &str = "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku";

    #[test]
    fn parses_at_uris_strictly() {
        assert!(parse_at_uri(POST_URI).is_ok());
        assert!(parse_at_uri("https://example.com/post").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/abc/extra").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/a b").is_err());
    }

    #[test]
    fn builds_subject_records_with_type_and_subject() {
        let record = build_subject_record("app.bsky.feed.like", POST_URI, POST_CID).unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.feed.like");
        assert_eq!(json["subject"]["uri"], POST_URI);
        assert_eq!(json["subject"]["cid"], POST_CID);
        assert!(json["createdAt"].is_string());
    }

    #[test]
    fn rejects_wrong_subject_and_cid() {
        assert!(build_subject_record("app.bsky.feed.like", POST_URI, "not-a-cid").is_err());
        assert!(
            build_subject_record(
                "app.bsky.feed.like",
                "at://did:plc:alice/app.bsky.graph.follow/abc",
                POST_CID
            )
            .is_err()
        );
    }

    #[test]
    fn builds_standard_site_reaction_records() {
        let document =
            build_standard_site_record(false, "at://did:plc:alice/site.standard.document/post-1")
                .unwrap();
        let json = serde_json::to_value(document).unwrap();
        assert_eq!(json["$type"], "site.standard.graph.recommend");
        assert_eq!(
            json["document"],
            "at://did:plc:alice/site.standard.document/post-1"
        );
        assert!(json["createdAt"].is_string());

        let publication =
            build_standard_site_record(true, "at://did:plc:alice/site.standard.publication/main")
                .unwrap();
        let json = serde_json::to_value(publication).unwrap();
        assert_eq!(json["$type"], "site.standard.graph.subscription");
        assert_eq!(
            json["publication"],
            "at://did:plc:alice/site.standard.publication/main"
        );

        assert!(
            build_standard_site_record(false, "at://did:plc:alice/site.standard.publication/main")
                .is_err()
        );
        assert!(build_standard_site_record(true, "https://example.com/publication").is_err());
    }

    #[test]
    fn builds_follow_records_with_subject_did() {
        let record = build_follow_record("did:plc:bob").unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.graph.follow");
        assert_eq!(json["subject"], "did:plc:bob");
        assert!(json["createdAt"].is_string());
        assert!(build_follow_record("bob.test").is_err());
    }

    #[test]
    fn finds_link_tag_and_mention_facets() {
        let text = "見て https://example.com/a. @alice.test #青空";
        let facets = find_facets(text);
        assert_eq!(facets.len(), 3);
        match &facets[0] {
            FacetCandidate::Link { start, end, uri } => {
                assert_eq!(&text[*start..*end], "https://example.com/a");
                assert_eq!(uri, "https://example.com/a");
            }
            _ => panic!("expected link"),
        }
        match &facets[1] {
            FacetCandidate::Mention { start, end, handle } => {
                assert_eq!(&text[*start..*end], "@alice.test");
                assert_eq!(handle, "alice.test");
            }
            _ => panic!("expected mention"),
        }
        match &facets[2] {
            FacetCandidate::Tag { start, end, tag } => {
                assert_eq!(&text[*start..*end], "#青空");
                assert_eq!(tag, "青空");
            }
            _ => panic!("expected tag"),
        }
    }

    #[test]
    fn builds_post_records_for_replies_and_quotes() {
        let root = PostReference {
            uri: POST_URI.into(),
            cid: POST_CID.into(),
        };
        let parent = PostReference {
            uri: "at://did:plc:alice/app.bsky.feed.post/parent".into(),
            cid: POST_CID.into(),
        };
        let record = build_post_record(
            "Hello",
            Some(&root),
            Some(&parent),
            Some(&root),
            vec![],
            &[],
        )
        .unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.feed.post");
        assert_eq!(json["text"], "Hello");
        assert_eq!(json["via"], "Urara Desktop");
        assert_eq!(json["reply"]["root"]["uri"], POST_URI);
        assert_eq!(json["reply"]["parent"]["cid"], POST_CID);
        assert_eq!(json["embed"]["$type"], "app.bsky.embed.record");
        assert_eq!(json["embed"]["record"]["uri"], POST_URI);

        assert!(build_post_record("", None, None, None, vec![], &[]).is_err());
        assert!(build_post_record("Hi", Some(&root), None, None, vec![], &[]).is_err());
        assert!(build_post_record("", None, None, Some(&root), vec![], &[]).is_ok());

        let bad = PostReference {
            uri: POST_URI.into(),
            cid: "not-a-cid".into(),
        };
        assert!(build_post_record("Hi", None, None, Some(&bad), vec![], &[]).is_err());
    }

    #[test]
    fn builds_image_and_record_with_media_embeds() {
        let image = UploadedImage {
            blob: serde_json::json!({
                "$type": "blob",
                "ref": { "$link": POST_CID },
                "mimeType": "image/jpeg",
                "size": 10,
            }),
            alt: "A cat".into(),
            width: Some(640),
            height: Some(480),
        };
        let quote = PostReference {
            uri: POST_URI.into(),
            cid: POST_CID.into(),
        };

        let images_only =
            build_post_record("", None, None, None, vec![], &[image.clone()]).unwrap();
        let json = serde_json::to_value(images_only).unwrap();
        assert_eq!(json["embed"]["$type"], "app.bsky.embed.images");
        assert_eq!(json["embed"]["images"][0]["alt"], "A cat");
        assert_eq!(json["embed"]["images"][0]["image"]["$type"], "blob");
        assert_eq!(json["embed"]["images"][0]["aspectRatio"]["width"], 640);
        assert_eq!(json["embed"]["images"][0]["aspectRatio"]["height"], 480);

        let combined =
            build_post_record("Look", None, None, Some(&quote), vec![], &[image.clone()]).unwrap();
        let json = serde_json::to_value(combined).unwrap();
        assert_eq!(json["embed"]["$type"], "app.bsky.embed.recordWithMedia");
        assert_eq!(json["embed"]["record"]["$type"], "app.bsky.embed.record");
        assert_eq!(json["embed"]["record"]["record"]["uri"], POST_URI);
        assert_eq!(json["embed"]["media"]["$type"], "app.bsky.embed.images");

        let too_many = vec![image; MAX_POST_IMAGES + 1];
        assert!(build_post_record("Hi", None, None, None, vec![], &too_many).is_err());
    }

    #[test]
    fn validates_base64_image_payloads() {
        let mut input = PostImageInput {
            data: "aGVsbG8=".into(),
            alt: "Greeting".into(),
            mime_type: "image/png".into(),
            width: Some(1),
            height: Some(1),
        };
        assert_eq!(decode_image(&input).unwrap(), b"hello");

        input.data = "data:image/png;base64,aGVsbG8=".into();
        assert_eq!(decode_image(&input).unwrap(), b"hello");

        input.mime_type = "image/svg+xml".into();
        assert!(decode_image(&input).is_err());

        input.mime_type = "image/png".into();
        input.data = "not base64!".into();
        assert!(decode_image(&input).is_err());
    }

    #[test]
    fn only_deletes_own_records_from_expected_collection() {
        let did = Did::new("did:plc:alice".into()).unwrap();
        assert!(own_record_target(POST_URI, "app.bsky.feed.post", &did).is_ok());
        assert!(own_record_target(POST_URI, "app.bsky.feed.like", &did).is_err());

        let other = Did::new("did:plc:bob".into()).unwrap();
        assert!(own_record_target(POST_URI, "app.bsky.feed.post", &other).is_err());
    }
}
