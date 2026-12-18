use serde_json::Value;

use crate::error::AppError;

const ENDPOINT: &str = "https://translate.googleapis.com/translate_a/single";
const MAX_TRANSLATE_CHARS: usize = 5000;

fn validate_target_lang(target_lang: &str) -> Result<String, String> {
    let target = target_lang.trim().to_ascii_lowercase();
    if target.is_empty()
        || target.len() > 16
        || !target
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err("invalid target language".into());
    }
    Ok(target)
}

/// Translate plain text into the requested language using the public Google
/// translate endpoint. Rich text facets and media are handled by the caller.
///
/// # Errors
///
/// Returns [`AppError::Translate`] when the input is empty or too long, or when
/// the upstream request fails.
pub async fn translate_text(text: &str, target_lang: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    if text.chars().count() > MAX_TRANSLATE_CHARS {
        return Err(AppError::Translate("text is too long".into()));
    }
    let target = validate_target_lang(target_lang).map_err(AppError::Translate)?;
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|error| AppError::Translate(error.to_string()))?;
    let response = client
        .get(ENDPOINT)
        .query(&[
            ("client", "gtx"),
            ("sl", "auto"),
            ("tl", target.as_str()),
            ("dt", "t"),
            ("q", text),
        ])
        .send()
        .await
        .map_err(|error| AppError::Translate(error.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Translate(format!(
            "translation request failed: {}",
            response.status()
        )));
    }
    let value: Value = response
        .json()
        .await
        .map_err(|error| AppError::Translate(error.to_string()))?;
    let mut translated = String::new();
    if let Some(chunks) = value.get(0).and_then(Value::as_array) {
        for chunk in chunks {
            if let Some(part) = chunk.get(0).and_then(Value::as_str) {
                translated.push_str(part);
            }
        }
    }
    if translated.trim().is_empty() {
        return Err(AppError::Translate("empty translation response".into()));
    }
    Ok(translated)
}

#[cfg(test)]
mod tests {
    use super::validate_target_lang;

    #[test]
    fn validates_target_language() {
        assert_eq!(validate_target_lang(" JA ").unwrap(), "ja");
        assert!(validate_target_lang("").is_err());
        assert!(validate_target_lang("ja; drop").is_err());
        assert!(validate_target_lang("a-very-long-language-code").is_err());
    }
}
