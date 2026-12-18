use atrium_api::com::atproto::repo::{create_record, get_record, put_record};
use atrium_api::types::string::{Cid, Datetime, Nsid, RecordKey};
use atrium_api::types::{TryIntoUnknown, Unknown};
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
    if text.is_empty() && quote.is_none() && images.is_empty() && poll.is_none() {
        return Err(AppError::Compose("post text is empty".into()));
    }
    if text.chars().count() > 3000 {
        return Err(AppError::Compose("post text is too long".into()));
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
    let record = build_post_record_with_options(
        text,
        reply_root,
        reply_parent,
        quote,
        facets,
        &uploaded,
        poll_embed,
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

/// Edit one of the active account's posts (text, facets, and language tags).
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
) -> Result<CreatedPost, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::Compose("post text is empty".into()));
    }
    if text.chars().count() > 3000 {
        return Err(AppError::Compose("post text is too long".into()));
    }
    let langs = validate_langs(langs).map_err(AppError::Compose)?;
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
    Ok(CreatedPost {
        uri: uri.to_string(),
        cid: output.cid.as_ref().to_string(),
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
