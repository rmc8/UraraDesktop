use atrium_api::com::atproto::repo::{create_record, delete_record, get_record, put_record};
use atrium_api::types::string::{Cid, Datetime, Nsid, RecordKey};
use atrium_api::types::{TryIntoUnknown, Unknown};
use base64::Engine as _;
use serde::{Deserialize, Serialize};

const POLL_COLLECTION: &str = "tech.tokimeki.poll.poll";
const THREADGATE_COLLECTION: &str = "app.bsky.feed.threadgate";
const POSTGATE_COLLECTION: &str = "app.bsky.feed.postgate";
const REPLY_RESTRICTIONS: [&str; 4] = ["everyone", "following", "mentioned", "nobody"];
const SELF_LABEL_VALUES: [&str; 7] = [
    "porn",
    "sexual",
    "nudity",
    "graphic-media",
    "violence",
    "hate",
    "spam",
];
const POLL_OPTIONS_MIN: usize = 2;
const POLL_OPTIONS_MAX: usize = 4;
const POLL_OPTION_MAX_CHARS: usize = 80;
const MAX_VIDEO_BYTES: usize = 50 * 1024 * 1024;
const ALLOWED_VIDEO_MIME_TYPES: [&str; 1] = ["video/mp4"];
const MAX_LINK_HTML_BYTES: usize = 512 * 1024;
const MAX_LINK_TITLE_CHARS: usize = 300;
const MAX_LINK_DESCRIPTION_CHARS: usize = 1000;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll_url: Option<String>,
}

/// Optional poll attached to a new post.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollInput {
    pub options: Vec<String>,
    pub ends_at: String,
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

/// Video attachment supplied by the frontend as base64-encoded bytes.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostVideoInput {
    pub data: String,
    #[serde(default)]
    pub alt: String,
    pub mime_type: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
}

/// Strong reference attached to a Standard.site link card.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkAssociatedRef {
    pub uri: String,
    pub cid: String,
}

/// Link card (external embed) supplied by the composer.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PostExternalInput {
    pub uri: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub thumb_url: Option<String>,
    #[serde(default)]
    pub associated_refs: Vec<LinkAssociatedRef>,
}

/// Metadata fetched for a link card preview.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkCardPreview {
    pub uri: String,
    pub title: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub associated_refs: Vec<LinkAssociatedRef>,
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

#[cfg(test)]
pub(super) fn build_post_record(
    text: &str,
    reply_root: Option<&PostReference>,
    reply_parent: Option<&PostReference>,
    quote: Option<&PostReference>,
    facets: Vec<serde_json::Value>,
    images: &[UploadedImage],
) -> Result<Unknown, String> {
    build_post_record_with_poll(text, reply_root, reply_parent, quote, facets, images, None)
}

pub(super) fn validate_self_labels(labels: Option<&[String]>) -> Result<Vec<String>, String> {
    let mut cleaned = Vec::new();
    for raw in labels.unwrap_or(&[]) {
        let label = raw.trim();
        if label.is_empty() {
            continue;
        }
        if !SELF_LABEL_VALUES.contains(&label) {
            return Err("invalid self label".into());
        }
        if !cleaned.iter().any(|item| item == label) {
            cleaned.push(label.to_string());
        }
    }
    Ok(cleaned)
}

pub(super) fn validate_langs(langs: Option<&[String]>) -> Result<Vec<String>, String> {
    let mut cleaned = Vec::new();
    for raw in langs.unwrap_or(&[]) {
        let lang = raw.trim();
        if lang.is_empty() {
            continue;
        }
        if lang.len() > 35
            || !lang
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
        {
            return Err("invalid post language".into());
        }
        if !cleaned.iter().any(|item| item == lang) {
            cleaned.push(lang.to_string());
        }
    }
    Ok(cleaned)
}

pub(super) fn build_postgate_record(post_uri: &str) -> Result<Unknown, String> {
    let mut value = serde_json::Map::new();
    value.insert("$type".into(), serde_json::json!(POSTGATE_COLLECTION));
    value.insert(
        "createdAt".into(),
        serde_json::json!(Datetime::now().as_str()),
    );
    value.insert("post".into(), serde_json::json!(post_uri));
    value.insert(
        "embeddingRules".into(),
        serde_json::json!([{"$type": "app.bsky.feed.postgate#disableRule"}]),
    );
    serde_json::Value::Object(value)
        .try_into_unknown()
        .map_err(|error| error.to_string())
}

pub(super) fn build_threadgate_record(
    post_uri: &str,
    reply_restriction: &str,
) -> Result<Unknown, String> {
    validate_post_uri(post_uri)?;
    if !REPLY_RESTRICTIONS.contains(&reply_restriction) {
        return Err("invalid reply restriction".into());
    }
    let mut record = serde_json::json!({
        "$type": THREADGATE_COLLECTION,
        "post": post_uri,
        "createdAt": Datetime::now().as_str(),
    });
    match reply_restriction {
        "nobody" => {
            record["allow"] = serde_json::json!([]);
        }
        "following" => {
            record["allow"] = serde_json::json!([{
                "$type": "app.bsky.feed.threadgate#followingRule",
            }]);
        }
        "mentioned" => {
            record["allow"] = serde_json::json!([{
                "$type": "app.bsky.feed.threadgate#mentionRule",
            }]);
        }
        _ => {}
    }
    record.try_into_unknown().map_err(|error| error.to_string())
}

#[cfg(test)]
pub(super) fn build_post_record_with_poll(
    text: &str,
    reply_root: Option<&PostReference>,
    reply_parent: Option<&PostReference>,
    quote: Option<&PostReference>,
    facets: Vec<serde_json::Value>,
    images: &[UploadedImage],
    poll_embed: Option<serde_json::Value>,
) -> Result<Unknown, String> {
    build_post_record_with_options(
        text,
        reply_root,
        reply_parent,
        quote,
        facets,
        images,
        poll_embed,
        &[],
        &[],
    )
}

fn decode_video_data(data: &str, mime_type: &str) -> Result<Vec<u8>, String> {
    let mime = mime_type.trim().to_ascii_lowercase();
    if !ALLOWED_VIDEO_MIME_TYPES.contains(&mime.as_str()) {
        return Err("unsupported video type".into());
    }
    let encoded = data.rsplit(',').next().unwrap_or_default().trim();
    if encoded.is_empty() {
        return Err("video data is empty".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "invalid video data".to_string())?;
    if bytes.is_empty() {
        return Err("video data is empty".into());
    }
    if bytes.len() > MAX_VIDEO_BYTES {
        return Err("video is too large".into());
    }
    Ok(bytes)
}

async fn build_video_embed(
    agent: &ViewerAgent,
    video: &PostVideoInput,
) -> Result<serde_json::Value, AppError> {
    let alt = video.alt.trim();
    if alt.chars().count() > MAX_IMAGE_ALT_CHARS {
        return Err(AppError::Compose("video alt text is too long".into()));
    }
    let bytes = decode_video_data(&video.data, &video.mime_type).map_err(AppError::Compose)?;
    let blob = agent
        .upload_video(bytes, &video.mime_type, "video.mp4")
        .await
        .map_err(AppError::Compose)?;
    let mut embed = serde_json::json!({
        "$type": "app.bsky.embed.video",
        "video": blob,
    });
    if !alt.is_empty() {
        embed["alt"] = serde_json::json!(alt);
    }
    if let (Some(width), Some(height)) = (video.width, video.height)
        && width > 0
        && height > 0
    {
        embed["aspectRatio"] = serde_json::json!({"width": width, "height": height});
    }
    Ok(embed)
}

fn validate_http_url(raw: &str, error: &str) -> Result<url::Url, AppError> {
    let parsed = url::Url::parse(raw.trim()).map_err(|_| AppError::Compose(error.into()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::Compose(error.into()));
    }
    Ok(parsed)
}

async fn fetch_limited_bytes(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|error| error.to_string())?;
    let response = client
        .get(url)
        .header(reqwest::header::USER_AGENT, "Urara Desktop")
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("request failed with status {}", response.status()));
    }
    let bytes = response.bytes().await.map_err(|error| error.to_string())?;
    if bytes.len() > max_bytes {
        return Err("response is too large".into());
    }
    Ok(bytes.to_vec())
}

async fn build_external_embed(
    agent: &ViewerAgent,
    external: &PostExternalInput,
) -> Result<serde_json::Value, AppError> {
    let parsed = validate_http_url(&external.uri, "invalid link URL")?;
    let uri = parsed.to_string();
    let title = if external.title.trim().is_empty() {
        uri.clone()
    } else {
        external
            .title
            .trim()
            .chars()
            .take(MAX_LINK_TITLE_CHARS)
            .collect()
    };
    let description: String = external
        .description
        .trim()
        .chars()
        .take(MAX_LINK_DESCRIPTION_CHARS)
        .collect();
    let mut payload = serde_json::json!({
        "uri": uri,
        "title": title,
    });
    if !description.is_empty() {
        payload["description"] = serde_json::json!(description);
    }
    let associated_refs = associated_refs_payload(&external.associated_refs);
    if !associated_refs.is_empty() {
        payload["associatedRefs"] = serde_json::json!(associated_refs);
    }
    if let Some(thumb_url) = external.thumb_url.as_deref()
        && let Ok(parsed_thumb) = validate_http_url(thumb_url, "invalid thumbnail URL")
        && let Ok(bytes) = fetch_limited_bytes(parsed_thumb.as_str(), 1_500_000).await
        && let Ok(blob) = agent.upload_blob(bytes).await
        && let Ok(blob) = serde_json::to_value(&blob)
    {
        payload["thumb"] = blob;
    }
    Ok(serde_json::json!({
        "$type": "app.bsky.embed.external",
        "external": payload,
    }))
}

fn decode_html_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

fn parse_html_attrs(tag: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let bytes = tag.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        while index < bytes.len() && !bytes[index].is_ascii_alphabetic() {
            index += 1;
        }
        let key_start = index;
        while index < bytes.len()
            && (bytes[index].is_ascii_alphanumeric()
                || matches!(bytes[index], b'-' | b'_' | b':' | b'.'))
        {
            index += 1;
        }
        if key_start == index {
            break;
        }
        let key = tag[key_start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b'=' {
            continue;
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let quote = bytes[index];
        let value = if quote == b'"' || quote == b'\'' {
            index += 1;
            let value_start = index;
            while index < bytes.len() && bytes[index] != quote {
                index += 1;
            }
            let value = tag[value_start..index].to_string();
            if index < bytes.len() {
                index += 1;
            }
            value
        } else {
            let value_start = index;
            while index < bytes.len() && !bytes[index].is_ascii_whitespace() && bytes[index] != b'>'
            {
                index += 1;
            }
            tag[value_start..index].to_string()
        };
        attrs.push((key, decode_html_entities(&value).trim().to_string()));
    }
    attrs
}

fn extract_meta_content(html: &str, names: &[&str]) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut metas: Vec<(String, String)> = Vec::new();
    let mut index = 0;
    while let Some(offset) = lower[index..].find("<meta") {
        let start = index + offset;
        let Some(end_offset) = lower[start..].find('>') else {
            break;
        };
        let end = start + end_offset;
        let attrs = parse_html_attrs(&html[start..end]);
        let key = attrs
            .iter()
            .find(|(name, _)| name == "property" || name == "name")
            .map(|(_, value)| value.to_ascii_lowercase());
        let content = attrs
            .iter()
            .find(|(name, _)| name == "content")
            .map(|(_, value)| value.clone());
        if let (Some(key), Some(content)) = (key, content)
            && !content.is_empty()
        {
            metas.push((key, content));
        }
        index = end + 1;
    }
    for name in names {
        if let Some((_, value)) = metas.iter().find(|(key, _)| key == name) {
            return Some(value.clone());
        }
    }
    None
}

fn extract_title_tag(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open_end = lower[start..].find('>')? + start + 1;
    let close = lower[open_end..].find("</title>")? + open_end;
    let title = html[open_end..close]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let title = decode_html_entities(title.trim());
    (!title.is_empty()).then_some(title)
}

pub(super) fn associated_refs_payload(refs: &[LinkAssociatedRef]) -> Vec<serde_json::Value> {
    let mut result: Vec<serde_json::Value> = Vec::new();
    for reference in refs {
        let uri = reference.uri.trim();
        let cid = reference.cid.trim();
        if !uri.starts_with("at://") || cid.parse::<Cid>().is_err() {
            continue;
        }
        if result
            .iter()
            .any(|item| item.get("uri").and_then(|value| value.as_str()) == Some(uri))
        {
            continue;
        }
        result.push(serde_json::json!({"uri": uri, "cid": cid}));
        if result.len() >= 10 {
            break;
        }
    }
    result
}

pub(super) fn extract_standard_site_uris(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut result: Vec<String> = Vec::new();
    let mut index = 0;
    while let Some(offset) = lower[index..].find("<link") {
        let start = index + offset;
        let Some(end_offset) = lower[start..].find('>') else {
            break;
        };
        let end = start + end_offset;
        let attrs = parse_html_attrs(&html[start..end]);
        let rel = attrs
            .iter()
            .find(|(name, _)| name == "rel")
            .map(|(_, value)| value.trim().to_ascii_lowercase());
        let href = attrs
            .iter()
            .find(|(name, _)| name == "href")
            .map(|(_, value)| value.trim().to_string());
        if let (Some(rel), Some(href)) = (rel, href)
            && matches!(
                rel.as_str(),
                "site.standard.document" | "site.standard.publication"
            )
            && href.starts_with("at://")
            && !result.contains(&href)
        {
            result.push(href);
        }
        index = end + 1;
    }
    result
}

pub(super) fn parse_associated_refs(value: &serde_json::Value) -> Vec<LinkAssociatedRef> {
    let items = value
        .get("view")
        .and_then(|view| view.get("external"))
        .and_then(|external| external.get("associatedRefs"))
        .or_else(|| value.get("associated_refs"))
        .or_else(|| value.get("associatedRefs"))
        .and_then(|refs| refs.as_array());
    let Some(items) = items else {
        return Vec::new();
    };
    let mut result: Vec<LinkAssociatedRef> = Vec::new();
    for item in items {
        let Some(uri) = item.get("uri").and_then(|value| value.as_str()) else {
            continue;
        };
        let Some(cid) = item.get("cid").and_then(|value| value.as_str()) else {
            continue;
        };
        if !uri.starts_with("at://") || cid.parse::<Cid>().is_err() {
            continue;
        }
        if result.iter().any(|existing| existing.uri == uri) {
            continue;
        }
        result.push(LinkAssociatedRef {
            uri: uri.to_string(),
            cid: cid.to_string(),
        });
        if result.len() >= 10 {
            break;
        }
    }
    result
}

async fn fetch_associated_refs(url: &str) -> Vec<LinkAssociatedRef> {
    let Ok(mut endpoint) = url::Url::parse("https://cardyb.bsky.app/v1/extract") else {
        return Vec::new();
    };
    endpoint.query_pairs_mut().append_pair("url", url);
    let Ok(bytes) = fetch_limited_bytes(endpoint.as_str(), 256 * 1024).await else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Vec::new();
    };
    parse_associated_refs(&value)
}

/// Fetch title, description, and thumbnail URL for a link card.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when the URL is invalid or the fetch fails.
pub async fn fetch_link_card(url: &str) -> Result<LinkCardPreview, AppError> {
    let parsed = validate_http_url(url, "invalid link URL")?;
    let bytes = fetch_limited_bytes(parsed.as_str(), MAX_LINK_HTML_BYTES)
        .await
        .map_err(AppError::Compose)?;
    let html = String::from_utf8_lossy(&bytes);
    let title = extract_meta_content(&html, &["og:title", "twitter:title"])
        .or_else(|| extract_title_tag(&html))
        .unwrap_or_else(|| parsed.as_str().to_string());
    let description = extract_meta_content(
        &html,
        &["og:description", "twitter:description", "description"],
    )
    .unwrap_or_default();
    let thumb_url = extract_meta_content(&html, &["og:image", "twitter:image"])
        .and_then(|raw| parsed.join(raw.trim()).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .map(|url| url.to_string());
    let associated_refs = if extract_standard_site_uris(&html).is_empty() {
        Vec::new()
    } else {
        fetch_associated_refs(parsed.as_str()).await
    };
    Ok(LinkCardPreview {
        uri: parsed.to_string(),
        title: title.chars().take(MAX_LINK_TITLE_CHARS).collect(),
        description: description
            .chars()
            .take(MAX_LINK_DESCRIPTION_CHARS)
            .collect(),
        thumb_url,
        associated_refs,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_post_record_with_options(
    text: &str,
    reply_root: Option<&PostReference>,
    reply_parent: Option<&PostReference>,
    quote: Option<&PostReference>,
    facets: Vec<serde_json::Value>,
    images: &[UploadedImage],
    poll_embed: Option<serde_json::Value>,
    langs: &[String],
    self_labels: &[String],
) -> Result<Unknown, String> {
    if images.len() > MAX_POST_IMAGES {
        return Err("too many images".into());
    }
    if poll_embed.is_some() && !images.is_empty() {
        return Err("poll cannot be combined with images".into());
    }
    if text.is_empty() && quote.is_none() && images.is_empty() && poll_embed.is_none() {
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
    if !langs.is_empty() {
        record["langs"] = serde_json::json!(langs);
    }
    if !self_labels.is_empty() {
        let values = self_labels
            .iter()
            .map(|label| serde_json::json!({ "val": label }))
            .collect::<Vec<_>>();
        record["labels"] = serde_json::json!({
            "$type": "com.atproto.label.defs#selfLabels",
            "values": values,
        });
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
    if let Some(poll) = poll_embed {
        if let Some(quote) = quote {
            record["embed"] = serde_json::json!({
                "$type": "app.bsky.embed.recordWithMedia",
                "record": validate_post_ref(quote)?,
                "media": poll,
            });
        } else {
            record["embed"] = poll;
        }
        return record.try_into_unknown().map_err(|error| error.to_string());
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

fn validate_poll_options(options: &[String]) -> Result<Vec<String>, String> {
    if !(POLL_OPTIONS_MIN..=POLL_OPTIONS_MAX).contains(&options.len()) {
        return Err("poll needs 2 to 4 options".into());
    }
    let mut cleaned = Vec::with_capacity(options.len());
    for raw in options {
        let option = raw.trim();
        if option.is_empty() || option.chars().count() > POLL_OPTION_MAX_CHARS {
            return Err("invalid poll option".into());
        }
        cleaned.push(option.to_string());
    }
    Ok(cleaned)
}

fn validate_poll_ends_at(ends_at: &str) -> Result<String, String> {
    let ends_at = ends_at.trim();
    if ends_at.is_empty() || ends_at.len() > 64 || !ends_at.contains('T') {
        return Err("invalid poll end time".into());
    }
    Ok(ends_at.to_string())
}

fn generate_poll_rkey() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    const ALPHABET: &[u8; 32] = b"234567abcdefghijklmnopqrstuvwxyz";
    let micros = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_micros())
        .unwrap_or_default() as u64;
    let mut value = (micros << 10) & 0x7FFF_FFFF_FFFF_FC00;
    let mut out = [0u8; 13];
    for index in (0..13).rev() {
        out[index] = ALPHABET[(value & 31) as usize];
        value >>= 5;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn build_poll_embed(url: &str, options: &[String]) -> serde_json::Value {
    let title = format!(
        "Poll: {}",
        options
            .iter()
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join(" / ")
    );
    let description = format!("{}\nPowered by TOKIMEKI", options.join(" / "));
    serde_json::json!({
        "$type": "app.bsky.embed.external",
        "external": {
            "uri": url,
            "title": title,
            "description": description,
        },
    })
}

pub(super) fn build_poll_record(
    post_uri: &str,
    post_cid: &str,
    options: &[String],
    ends_at: &str,
) -> Result<Unknown, String> {
    validate_post_uri(post_uri)?;
    post_cid
        .parse::<Cid>()
        .map_err(|_| "invalid post CID".to_string())?;
    let options = validate_poll_options(options)?;
    let ends_at = validate_poll_ends_at(ends_at)?;
    let value = serde_json::json!({
        "$type": POLL_COLLECTION,
        "subject": {
            "uri": post_uri,
            "cid": post_cid,
        },
        "options": options,
        "createdAt": Datetime::now().as_str(),
        "endsAt": ends_at,
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Create a new post, reply, or quote for the active account.
#[allow(clippy::too_many_arguments)]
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
    video: Option<&PostVideoInput>,
    external: Option<&PostExternalInput>,
    poll: Option<&PollInput>,
    langs: Option<&[String]>,
    reply_restriction: Option<&str>,
    allow_quotes: Option<bool>,
    self_labels: Option<&[String]>,
) -> Result<CreatedPost, AppError> {
    let text = text.trim();
    if images.len() > MAX_POST_IMAGES {
        return Err(AppError::Compose("too many images".into()));
    }
    let langs = validate_langs(langs).map_err(AppError::Compose)?;
    let self_labels = validate_self_labels(self_labels).map_err(AppError::Compose)?;
    let reply_restriction = reply_restriction.map(str::trim).unwrap_or("everyone");
    if !REPLY_RESTRICTIONS.contains(&reply_restriction) {
        return Err(AppError::Compose("invalid reply restriction".into()));
    }
    let gate_restriction = if reply_root.is_none() && reply_restriction != "everyone" {
        Some(reply_restriction)
    } else {
        None
    };
    if text.is_empty()
        && quote.is_none()
        && images.is_empty()
        && poll.is_none()
        && video.is_none()
        && external.is_none()
    {
        return Err(AppError::Compose("post text is empty".into()));
    }
    if text.chars().count() > 3000 {
        return Err(AppError::Compose("post text is too long".into()));
    }
    let media_kinds = usize::from(!images.is_empty())
        + usize::from(video.is_some())
        + usize::from(external.is_some())
        + usize::from(poll.is_some());
    if media_kinds > 1 {
        return Err(AppError::Compose(
            "post can only include one media type".into(),
        ));
    }
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let poll_plan = if let Some(poll) = poll {
        if !images.is_empty() {
            return Err(AppError::Compose(
                "poll cannot be combined with images".into(),
            ));
        }
        let options = validate_poll_options(&poll.options).map_err(AppError::Compose)?;
        let ends_at = validate_poll_ends_at(&poll.ends_at).map_err(AppError::Compose)?;
        let rkey = generate_poll_rkey();
        let url = format!(
            "https://poll.tokimeki.tech/p/{}/{}?options={}",
            did.as_str(),
            rkey,
            options.len()
        );
        Some((rkey, url, options, ends_at))
    } else {
        None
    };
    let uploaded = upload_post_images(agent, images).await?;
    let facets = build_facets(agent, text).await;
    let poll_embed = poll_plan
        .as_ref()
        .map(|(_, url, options, _)| build_poll_embed(url, options));
    let video_embed = match video {
        Some(video) => Some(build_video_embed(agent, video).await?),
        None => None,
    };
    let external_embed = match external {
        Some(external) => Some(build_external_embed(agent, external).await?),
        None => None,
    };
    let media_embed = poll_embed.or(video_embed).or(external_embed);
    let record = build_post_record_with_options(
        text,
        reply_root,
        reply_parent,
        quote,
        facets,
        &uploaded,
        media_embed,
        &langs,
        &self_labels,
    )
    .map_err(AppError::Compose)?;
    let collection =
        Nsid::new(POST_COLLECTION.into()).map_err(|error| AppError::Compose(error.into()))?;
    let input = create_record::InputData {
        collection,
        record,
        repo: did.clone().into(),
        rkey: None,
        swap_commit: None,
        validate: None,
    };
    let output = agent
        .create_record(input.into())
        .await
        .map_err(AppError::Compose)?;
    let post_uri = output.uri;
    let post_cid = output.cid.as_ref().to_string();
    if let Some(restriction) = gate_restriction {
        let gate_result = (|| -> Result<create_record::InputData, String> {
            let collection = Nsid::new(THREADGATE_COLLECTION.into()).map_err(|e| e.to_string())?;
            let record = build_threadgate_record(&post_uri, restriction)?;
            let rkey = post_uri
                .rsplit('/')
                .next()
                .ok_or_else(|| "missing post rkey".to_string())?;
            let rkey = RecordKey::new(rkey.to_string()).map_err(|e| e.to_string())?;
            Ok(create_record::InputData {
                collection,
                record,
                repo: did.clone().into(),
                rkey: Some(rkey),
                swap_commit: None,
                validate: None,
            })
        })();
        let gate_input = match gate_result {
            Ok(input) => input,
            Err(error) => {
                let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
                return Err(AppError::Compose(error));
            }
        };
        if let Err(error) = agent.create_record(gate_input.into()).await {
            let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
            return Err(AppError::Compose(error));
        }
    }
    if reply_root.is_none() && allow_quotes == Some(false) {
        let postgate_result = (|| -> Result<create_record::InputData, String> {
            let collection = Nsid::new(POSTGATE_COLLECTION.into()).map_err(|e| e.to_string())?;
            let record = build_postgate_record(&post_uri)?;
            let rkey = post_uri
                .rsplit('/')
                .next()
                .ok_or_else(|| "missing post rkey".to_string())?;
            let rkey = RecordKey::new(rkey.to_string()).map_err(|e| e.to_string())?;
            Ok(create_record::InputData {
                collection,
                record,
                repo: did.clone().into(),
                rkey: Some(rkey),
                swap_commit: None,
                validate: None,
            })
        })();
        let postgate_input = match postgate_result {
            Ok(input) => input,
            Err(error) => {
                let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
                return Err(AppError::Compose(error));
            }
        };
        if let Err(error) = agent.create_record(postgate_input.into()).await {
            let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
            return Err(AppError::Compose(error));
        }
    }
    if let Some((poll_rkey, poll_url, options, ends_at)) = poll_plan {
        let poll_result = (|| -> Result<create_record::InputData, String> {
            let collection = Nsid::new(POLL_COLLECTION.into()).map_err(|e| e.to_string())?;
            let record = build_poll_record(&post_uri, &post_cid, &options, &ends_at)?;
            let rkey = RecordKey::new(poll_rkey).map_err(|e| e.to_string())?;
            Ok(create_record::InputData {
                collection,
                record,
                repo: did.into(),
                rkey: Some(rkey),
                swap_commit: None,
                validate: None,
            })
        })();
        let poll_input = match poll_result {
            Ok(input) => input,
            Err(error) => {
                let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
                return Err(AppError::Compose(error));
            }
        };
        if let Err(error) = agent.create_record(poll_input.into()).await {
            let _ = super::delete_own_record(agent, &post_uri, POST_COLLECTION).await;
            return Err(AppError::Compose(error));
        }
        return Ok(CreatedPost {
            uri: post_uri,
            cid: post_cid,
            poll_url: Some(poll_url),
        });
    }
    Ok(CreatedPost {
        uri: post_uri,
        cid: post_cid,
        poll_url: None,
    })
}

/// Current reply and quote gate settings for one of the active account's posts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostGates {
    pub reply_restriction: String,
    pub allow_quotes: bool,
}

async fn fetch_gate_record(
    agent: &ViewerAgent,
    did: &atrium_api::types::string::Did,
    collection: &str,
    rkey: &str,
) -> Option<(serde_json::Value, Option<atrium_api::types::string::Cid>)> {
    let collection = Nsid::new(collection.to_string()).ok()?;
    let rkey = RecordKey::new(rkey.to_string()).ok()?;
    let params = get_record::ParametersData {
        cid: None,
        collection,
        repo: did.clone().into(),
        rkey,
    };
    let output = agent.get_record(params.into()).await.ok()?;
    let value = serde_json::to_value(&output.value).ok()?;
    Some((value, output.cid))
}

fn parse_threadgate_restriction(value: &serde_json::Value) -> String {
    let Some(allow) = value.get("allow").and_then(serde_json::Value::as_array) else {
        return "everyone".to_string();
    };
    if allow.is_empty() {
        return "nobody".to_string();
    }
    for rule in allow {
        let rule_type = rule
            .get("$type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        if rule_type.ends_with("followingRule") {
            return "following".to_string();
        }
        if rule_type.ends_with("mentionRule") {
            return "mentioned".to_string();
        }
        if rule_type.ends_with("listRule") {
            return "list".to_string();
        }
    }
    "everyone".to_string()
}

fn parse_allow_quotes(value: Option<&serde_json::Value>) -> bool {
    let Some(value) = value else {
        return true;
    };
    let disabled = value
        .get("embeddingRules")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|rules| {
            rules.iter().any(|rule| {
                rule.get("$type")
                    .and_then(serde_json::Value::as_str)
                    .is_some_and(|kind| kind.ends_with("disableRule"))
            })
        });
    !disabled
}

/// Fetch the current reply and quote gate settings for the active account's post.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when the post URI is invalid or not owned by the account.
pub async fn fetch_post_gates(agent: &ViewerAgent, post_uri: &str) -> Result<PostGates, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (_, rkey) =
        super::own_record_target(post_uri, POST_COLLECTION, &did).map_err(AppError::Compose)?;
    let rkey = rkey.as_str();
    let threadgate = fetch_gate_record(agent, &did, THREADGATE_COLLECTION, rkey).await;
    let postgate = fetch_gate_record(agent, &did, POSTGATE_COLLECTION, rkey).await;
    Ok(PostGates {
        reply_restriction: threadgate
            .as_ref()
            .map(|(value, _)| parse_threadgate_restriction(value))
            .unwrap_or_else(|| "everyone".to_string()),
        allow_quotes: parse_allow_quotes(postgate.as_ref().map(|(value, _)| value)),
    })
}

/// Update the reply and quote gate records for the active account's post.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when validation or a record write fails.
pub async fn update_post_gates(
    agent: &ViewerAgent,
    post_uri: &str,
    reply_restriction: &str,
    allow_quotes: bool,
) -> Result<PostGates, AppError> {
    let restriction = reply_restriction.trim();
    if !["everyone", "following", "mentioned", "nobody", "list"].contains(&restriction) {
        return Err(AppError::Compose("invalid reply restriction".into()));
    }
    validate_post_uri(post_uri).map_err(AppError::Compose)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (_, rkey) =
        super::own_record_target(post_uri, POST_COLLECTION, &did).map_err(AppError::Compose)?;
    let rkey_string = rkey.as_str().to_string();
    let threadgate = fetch_gate_record(agent, &did, THREADGATE_COLLECTION, &rkey_string).await;
    let postgate = fetch_gate_record(agent, &did, POSTGATE_COLLECTION, &rkey_string).await;

    if restriction != "list" {
        if restriction == "everyone" {
            if threadgate.is_some() {
                let collection = Nsid::new(THREADGATE_COLLECTION.into())
                    .map_err(|error| AppError::Compose(error.into()))?;
                let input = delete_record::InputData {
                    collection,
                    repo: did.clone().into(),
                    rkey: rkey.clone(),
                    swap_commit: None,
                    swap_record: None,
                };
                agent
                    .delete_record(input.into())
                    .await
                    .map_err(AppError::Compose)?;
            }
        } else {
            let collection = Nsid::new(THREADGATE_COLLECTION.into())
                .map_err(|error| AppError::Compose(error.into()))?;
            let record =
                build_threadgate_record(post_uri, restriction).map_err(AppError::Compose)?;
            let input = put_record::InputData {
                collection,
                record,
                repo: did.clone().into(),
                rkey: rkey.clone(),
                swap_commit: None,
                swap_record: threadgate.as_ref().and_then(|(_, cid)| cid.clone()),
                validate: None,
            };
            agent
                .put_record(input.into())
                .await
                .map_err(AppError::Compose)?;
        }
    }

    if allow_quotes {
        if postgate.is_some() {
            let collection = Nsid::new(POSTGATE_COLLECTION.into())
                .map_err(|error| AppError::Compose(error.into()))?;
            let input = delete_record::InputData {
                collection,
                repo: did.clone().into(),
                rkey: rkey.clone(),
                swap_commit: None,
                swap_record: None,
            };
            agent
                .delete_record(input.into())
                .await
                .map_err(AppError::Compose)?;
        }
    } else {
        let collection = Nsid::new(POSTGATE_COLLECTION.into())
            .map_err(|error| AppError::Compose(error.into()))?;
        let record = build_postgate_record(post_uri).map_err(AppError::Compose)?;
        let input = put_record::InputData {
            collection,
            record,
            repo: did.clone().into(),
            rkey,
            swap_commit: None,
            swap_record: postgate.as_ref().and_then(|(_, cid)| cid.clone()),
            validate: None,
        };
        agent
            .put_record(input.into())
            .await
            .map_err(AppError::Compose)?;
    }

    Ok(PostGates {
        reply_restriction: if restriction == "list" {
            threadgate
                .as_ref()
                .map(|(value, _)| parse_threadgate_restriction(value))
                .unwrap_or_else(|| "everyone".to_string())
        } else {
            restriction.to_string()
        },
        allow_quotes,
    })
}

/// Fresh record data needed to edit one of the active account's posts.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostEditTarget {
    pub cid: String,
    pub text: String,
    pub langs: Vec<String>,
    pub image_alts: Vec<String>,
    pub labels: Vec<String>,
    pub can_label: bool,
}

fn record_media(record: &serde_json::Value) -> Option<&serde_json::Value> {
    let embed = record.get("embed")?;
    if embed.get("$type").and_then(serde_json::Value::as_str)
        == Some("app.bsky.embed.recordWithMedia#main")
    {
        embed.get("media")
    } else {
        Some(embed)
    }
}

fn media_alt_items(media: &serde_json::Value) -> Option<(&'static str, Vec<&serde_json::Value>)> {
    match media
        .get("$type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
    {
        "app.bsky.embed.images#main" => Some((
            "images",
            media
                .get("images")
                .and_then(serde_json::Value::as_array)?
                .iter()
                .collect(),
        )),
        "app.bsky.embed.gallery#main" => Some((
            "items",
            media
                .get("items")
                .and_then(serde_json::Value::as_array)?
                .iter()
                .filter(|item| item.get("alt").is_some())
                .collect(),
        )),
        _ => None,
    }
}

fn extract_image_alts(record: &serde_json::Value) -> Vec<String> {
    let Some(media) = record_media(record) else {
        return Vec::new();
    };
    let Some((_, items)) = media_alt_items(media) else {
        return Vec::new();
    };
    items
        .into_iter()
        .map(|item| {
            item.get("alt")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}

fn extract_self_label_values(record: &serde_json::Value) -> Vec<String> {
    let Some(labels) = record.get("labels") else {
        return Vec::new();
    };
    if labels.get("$type").and_then(serde_json::Value::as_str)
        != Some("com.atproto.label.defs#selfLabels")
    {
        return Vec::new();
    }
    labels
        .get("values")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| {
                    value
                        .get("val")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn record_can_label(record: &serde_json::Value) -> bool {
    if let Some(labels) = record.get("labels")
        && labels.get("$type").and_then(serde_json::Value::as_str)
            != Some("com.atproto.label.defs#selfLabels")
    {
        return false;
    }
    let Some(media) = record_media(record) else {
        return false;
    };
    matches!(
        media
            .get("$type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default(),
        "app.bsky.embed.images#main"
            | "app.bsky.embed.gallery#main"
            | "app.bsky.embed.video#main"
            | "app.bsky.embed.external#main"
    )
}

fn apply_embed_alts(record: &mut serde_json::Value, alts: &[String]) -> Result<(), String> {
    if alts.is_empty() {
        return Ok(());
    }
    let record_with_media = record
        .get("embed")
        .and_then(|embed| embed.get("$type"))
        .and_then(serde_json::Value::as_str)
        == Some("app.bsky.embed.recordWithMedia#main");
    let media = if record_with_media {
        record
            .get_mut("embed")
            .and_then(|embed| embed.get_mut("media"))
    } else {
        record.get_mut("embed")
    };
    let Some(media) = media else {
        return Ok(());
    };
    let media_type = media
        .get("$type")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let (field, skip_missing_alt) = match media_type.as_str() {
        "app.bsky.embed.images#main" => ("images", false),
        "app.bsky.embed.gallery#main" => ("items", true),
        _ => return Ok(()),
    };
    let Some(items) = media
        .get_mut(field)
        .and_then(serde_json::Value::as_array_mut)
    else {
        return Ok(());
    };
    let mut alt_index = 0usize;
    for item in items.iter_mut() {
        let Some(object) = item.as_object_mut() else {
            continue;
        };
        if skip_missing_alt && !object.contains_key("alt") {
            continue;
        }
        let Some(alt) = alts.get(alt_index) else {
            break;
        };
        alt_index += 1;
        let trimmed = alt.trim();
        if trimmed.chars().count() > MAX_IMAGE_ALT_CHARS {
            return Err("image alt text is too long".into());
        }
        if trimmed.is_empty() {
            object.remove("alt");
        } else {
            object.insert("alt".into(), serde_json::json!(trimmed));
        }
    }
    Ok(())
}

/// Fetch the current record state needed to open the edit dialog.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when the post URI is invalid or not owned by the
/// active account, or the record lookup fails.
pub async fn fetch_post_edit_target(
    agent: &ViewerAgent,
    post_uri: &str,
) -> Result<PostEditTarget, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let uri = post_uri.trim();
    let (collection, rkey) =
        super::own_record_target(uri, POST_COLLECTION, &did).map_err(AppError::Compose)?;
    let current = agent
        .get_record(
            get_record::ParametersData {
                cid: None,
                collection,
                repo: did.into(),
                rkey,
            }
            .into(),
        )
        .await
        .map_err(AppError::Compose)?;
    let cid = current
        .cid
        .ok_or_else(|| AppError::Compose("post record has no cid".into()))?;
    let record = serde_json::to_value(&current.value)
        .map_err(|error| AppError::Compose(error.to_string()))?;
    let text = record
        .get("text")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
    let langs = record
        .get("langs")
        .and_then(serde_json::Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok(PostEditTarget {
        cid: cid.as_ref().to_string(),
        text,
        langs,
        image_alts: extract_image_alts(&record),
        labels: extract_self_label_values(&record),
        can_label: record_can_label(&record),
    })
}

/// Edit one of the active account's posts (text, facets, language tags, image
/// ALT text, and self-labels). Existing self-labels are preserved.
///
/// # Errors
///
/// Returns [`AppError::Compose`] when validation, the record lookup, or the
/// write fails.
pub async fn edit_post(
    agent: &ViewerAgent,
    post_uri: &str,
    text: &str,
    langs: Option<&[String]>,
    alts: Option<&[String]>,
    self_labels: Option<&[String]>,
) -> Result<CreatedPost, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Compose("post text is empty".into()));
    }
    if text.chars().count() > 3000 {
        return Err(AppError::Compose("post text is too long".into()));
    }
    let langs = validate_langs(langs).map_err(AppError::Compose)?;
    let incoming_labels = validate_self_labels(self_labels).map_err(AppError::Compose)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let uri = post_uri.trim();
    let (collection, rkey) =
        super::own_record_target(uri, POST_COLLECTION, &did).map_err(AppError::Compose)?;
    let current = agent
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
        .map_err(AppError::Compose)?;
    let mut record = serde_json::to_value(&current.value)
        .map_err(|error| AppError::Compose(error.to_string()))?;
    let existing_labels = extract_self_label_values(&record);
    let mut merged_labels = existing_labels;
    for label in incoming_labels {
        if !merged_labels.iter().any(|existing| existing == &label) {
            merged_labels.push(label);
        }
    }
    if let Some(alts) = alts {
        apply_embed_alts(&mut record, alts).map_err(AppError::Compose)?;
    }
    let facets = build_facets(agent, text).await;
    let Some(object) = record.as_object_mut() else {
        return Err(AppError::Compose("post record is invalid".into()));
    };
    object.insert("text".into(), serde_json::json!(text));
    if facets.is_empty() {
        object.remove("facets");
    } else {
        object.insert("facets".into(), serde_json::Value::Array(facets));
    }
    if langs.is_empty() {
        object.remove("langs");
    } else {
        object.insert("langs".into(), serde_json::json!(langs));
    }
    if !merged_labels.is_empty() {
        let values = merged_labels
            .iter()
            .map(|label| serde_json::json!({"val": label}))
            .collect::<Vec<_>>();
        object.insert(
            "labels".into(),
            serde_json::json!({
                "$type": "com.atproto.label.defs#selfLabels",
                "values": values,
            }),
        );
    }
    let record = record
        .try_into_unknown()
        .map_err(|error| AppError::Compose(error.to_string()))?;
    let input = put_record::InputData {
        collection,
        record,
        repo: did.into(),
        rkey,
        swap_commit: None,
        swap_record: current.cid,
        validate: None,
    };
    let output = agent
        .put_record(input.into())
        .await
        .map_err(AppError::Compose)?;
    let new_cid = output.cid.as_ref().to_string();
    let delays_ms: [u64; 8] = [500, 1000, 1000, 1500, 2000, 2000, 3000, 4000];
    let mut confirmed = false;
    for delay in delays_ms {
        tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
        if let Ok(posts) = crate::atproto::timeline::fetch_posts(agent, vec![uri.to_string()]).await
            && posts
                .iter()
                .any(|post| post.id == uri && post.cid == new_cid)
        {
            confirmed = true;
            break;
        }
    }
    if !confirmed {
        return Err(AppError::Compose("edit not confirmed".into()));
    }
    Ok(CreatedPost {
        uri: uri.to_string(),
        cid: new_cid,
        poll_url: None,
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
mod gate_tests {
    use super::{parse_allow_quotes, parse_threadgate_restriction};
    use serde_json::json;

    #[test]
    fn parses_threadgate_restriction_rules() {
        assert_eq!(parse_threadgate_restriction(&json!({})), "everyone");
        assert_eq!(
            parse_threadgate_restriction(&json!({"allow": []})),
            "nobody"
        );
        assert_eq!(
            parse_threadgate_restriction(&json!({
                "allow": [{"$type": "app.bsky.feed.threadgate#followingRule"}]
            })),
            "following"
        );
        assert_eq!(
            parse_threadgate_restriction(&json!({
                "allow": [{"$type": "app.bsky.feed.threadgate#mentionRule"}]
            })),
            "mentioned"
        );
        assert_eq!(
            parse_threadgate_restriction(&json!({
                "allow": [{"$type": "app.bsky.feed.threadgate#listRule"}]
            })),
            "list"
        );
    }

    #[test]
    fn parses_quote_gate_rules() {
        assert!(parse_allow_quotes(None));
        assert!(parse_allow_quotes(Some(&json!({}))));
        assert!(!parse_allow_quotes(Some(&json!({
            "embeddingRules": [{"$type": "app.bsky.feed.postgate#disableRule"}]
        }))));
    }
}
