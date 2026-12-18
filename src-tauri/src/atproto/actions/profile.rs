use atrium_api::com::atproto::repo::{get_record, put_record};
use atrium_api::types::TryIntoUnknown;
use atrium_api::types::string::{Nsid, RecordKey};
use serde::Deserialize;

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::decode_image_data;

const PROFILE_COLLECTION: &str = "app.bsky.actor.profile";
const PROFILE_RKEY: &str = "self";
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
