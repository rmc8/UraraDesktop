use atrium_api::com::atproto::repo::create_record;
use atrium_api::types::string::{Cid, Datetime, Nsid};
use atrium_api::types::{TryIntoUnknown, Unknown};
use serde::{Deserialize, Serialize};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::{
    MAX_IMAGE_ALT_CHARS, MAX_POST_IMAGES, POST_COLLECTION, decode_image_data, delete_own_record,
    validate_post_uri,
};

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

#[derive(Debug, Clone)]
pub(super) struct UploadedImage {
    pub(super) blob: serde_json::Value,
    pub(super) alt: String,
    pub(super) width: Option<u32>,
    pub(super) height: Option<u32>,
}

pub(super) enum FacetCandidate {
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

pub(super) fn find_facets(text: &str) -> Vec<FacetCandidate> {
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

pub(super) fn decode_image(image: &PostImageInput) -> Result<Vec<u8>, String> {
    if image.alt.trim().chars().count() > MAX_IMAGE_ALT_CHARS {
        return Err("image alt text is too long".into());
    }
    decode_image_data(&image.data, &image.mime_type)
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

pub(super) fn build_post_record(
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
