use atrium_api::app::bsky::graph::get_list;
use atrium_api::com::atproto::repo::{create_record, get_record, put_record};
use atrium_api::types::string::{Datetime, Did, Nsid};
use atrium_api::types::{Object, TryIntoUnknown, Unknown};

use crate::atproto::timeline::{ListMemberPage, ListMemberSummary, is_http_url};
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::delete_own_record;

const LIST_COLLECTION: &str = "app.bsky.graph.list";
const LISTITEM_COLLECTION: &str = "app.bsky.graph.listitem";
const CURATELIST_PURPOSE: &str = "app.bsky.graph.defs#curatelist";
const MODLIST_PURPOSE: &str = "app.bsky.graph.defs#modlist";
const MAX_NAME_CHARS: usize = 500;
const MAX_DESCRIPTION_CHARS: usize = 3000;

fn validate_list_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err("invalid list name".into());
    }
    Ok(name.to_string())
}

fn validate_description(description: &str) -> Result<Option<String>, String> {
    let description = description.trim();
    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err("list description is too long".into());
    }
    Ok(if description.is_empty() {
        None
    } else {
        Some(description.to_string())
    })
}

fn resolve_list_purpose(purpose: Option<&str>) -> Result<&'static str, String> {
    match purpose.map(str::trim) {
        None | Some("") | Some("curatelist") | Some(CURATELIST_PURPOSE) => Ok(CURATELIST_PURPOSE),
        Some("modlist") | Some(MODLIST_PURPOSE) => Ok(MODLIST_PURPOSE),
        Some(_) => Err("invalid list purpose".into()),
    }
}

fn list_record_value(
    name: &str,
    description: Option<&str>,
    purpose: &str,
) -> Result<Unknown, String> {
    let mut value = serde_json::json!({
        "$type": LIST_COLLECTION,
        "purpose": purpose,
        "name": name,
        "createdAt": Datetime::now().as_str(),
    });
    if let Some(description) = description {
        value["description"] = serde_json::Value::String(description.to_string());
    }
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Create a curation list for the active account and return its AT-URI.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the name or description is invalid or the
/// record cannot be created.
pub async fn create_list(
    agent: &ViewerAgent,
    name: &str,
    description: &str,
    purpose: Option<&str>,
) -> Result<String, AppError> {
    let name = validate_list_name(name).map_err(AppError::Timeline)?;
    let description = validate_description(description).map_err(AppError::Timeline)?;
    let purpose = resolve_list_purpose(purpose).map_err(AppError::Timeline)?;
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let record =
        list_record_value(&name, description.as_deref(), purpose).map_err(AppError::Timeline)?;
    let collection =
        Nsid::new(LIST_COLLECTION.into()).map_err(|error| AppError::Timeline(error.into()))?;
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
        .map_err(AppError::Timeline)?;
    Ok(output.uri)
}

/// Update the name and description of an owned list record.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the URI is not an owned list record or
/// the update fails.
pub async fn update_list(
    agent: &ViewerAgent,
    list_uri: &str,
    name: &str,
    description: &str,
) -> Result<(), AppError> {
    let name = validate_list_name(name).map_err(AppError::Timeline)?;
    let description = validate_description(description).map_err(AppError::Timeline)?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, rkey) =
        super::parse_at_uri(list_uri.trim()).map_err(AppError::Timeline)?;
    if repo.as_ref() != did.as_str() || collection.as_str() != LIST_COLLECTION {
        return Err(AppError::Timeline(
            "list does not belong to the active account".into(),
        ));
    }
    let existing = agent
        .get_record(
            get_record::ParametersData {
                cid: None,
                collection: collection.clone(),
                repo: repo.clone(),
                rkey: rkey.clone(),
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    let mut value = serde_json::to_value(&existing.value).unwrap_or_else(|_| serde_json::json!({}));
    if !value.is_object() {
        value = serde_json::json!({});
    }
    value["$type"] = serde_json::json!(LIST_COLLECTION);
    value["name"] = serde_json::json!(name);
    match description {
        Some(description) => value["description"] = serde_json::json!(description),
        None => {
            if let Some(object) = value.as_object_mut() {
                object.remove("description");
            }
        }
    }
    let record: Unknown = value
        .try_into_unknown()
        .map_err(|error| AppError::Timeline(error.to_string()))?;
    let input = put_record::InputData {
        collection,
        record,
        repo,
        rkey,
        swap_commit: None,
        swap_record: None,
        validate: None,
    };
    agent
        .put_record(input.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(())
}

/// Delete an owned list record.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the record cannot be deleted.
pub async fn delete_list(agent: &ViewerAgent, list_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, list_uri, LIST_COLLECTION)
        .await
        .map_err(|error| match error {
            AppError::PostAction(detail) => AppError::Timeline(detail),
            other => other,
        })
}

/// Fetch one page of members in a list.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_list_members(
    agent: &ViewerAgent,
    list_uri: &str,
    cursor: Option<String>,
) -> Result<ListMemberPage, AppError> {
    let list_uri = list_uri.trim();
    if list_uri.is_empty() {
        return Err(AppError::Timeline("invalid list URI".into()));
    }
    let params = get_list::ParametersData {
        cursor,
        limit: None,
        list: list_uri.to_string(),
    };
    let output = agent
        .get_list(params.into())
        .await
        .map_err(AppError::Timeline)?;
    let members = output
        .items
        .into_iter()
        .map(|item| {
            let Object { data: item, .. } = item;
            let Object { data: profile, .. } = item.subject;
            ListMemberSummary {
                uri: item.uri,
                did: profile.did.as_str().to_string(),
                handle: profile.handle.as_str().to_string(),
                display_name: profile.display_name,
                avatar: profile.avatar.filter(|url| is_http_url(url)),
            }
        })
        .collect();
    Ok(ListMemberPage {
        members,
        cursor: output.cursor,
    })
}

/// Add a handle or DID to an owned list and return the new listitem URI.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the actor or list is invalid or the
/// record cannot be created.
pub async fn add_list_member(
    agent: &ViewerAgent,
    list_uri: &str,
    actor: &str,
) -> Result<String, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, _) = super::parse_at_uri(list_uri.trim()).map_err(AppError::Timeline)?;
    if repo.as_ref() != did.as_str() || collection.as_str() != LIST_COLLECTION {
        return Err(AppError::Timeline(
            "list does not belong to the active account".into(),
        ));
    }
    let actor = actor.trim().trim_start_matches('@');
    if actor.is_empty() {
        return Err(AppError::Timeline("invalid list member".into()));
    }
    let subject: Did = match actor.parse::<Did>() {
        Ok(did) => did,
        Err(_) => agent
            .resolve_handle(actor)
            .await
            .map_err(AppError::Timeline)?,
    };
    let value = serde_json::json!({
        "$type": LISTITEM_COLLECTION,
        "subject": subject.as_str(),
        "list": list_uri.trim(),
        "createdAt": Datetime::now().as_str(),
    });
    let record: Unknown = value
        .try_into_unknown()
        .map_err(|error| AppError::Timeline(error.to_string()))?;
    let collection =
        Nsid::new(LISTITEM_COLLECTION.into()).map_err(|error| AppError::Timeline(error.into()))?;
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
        .map_err(AppError::Timeline)?;
    Ok(output.uri)
}

/// Remove an owned listitem record from a list.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the record cannot be deleted.
pub async fn remove_list_member(agent: &ViewerAgent, item_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, item_uri, LISTITEM_COLLECTION)
        .await
        .map_err(|error| match error {
            AppError::PostAction(detail) => AppError::Timeline(detail),
            other => other,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_list_names_and_descriptions() {
        assert_eq!(validate_list_name(" Friends ").unwrap(), "Friends");
        assert!(validate_list_name("   ").is_err());
        assert!(validate_list_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
        assert_eq!(validate_description("  ").unwrap(), None);
        assert_eq!(
            validate_description(" Bio ").unwrap().as_deref(),
            Some("Bio")
        );
        assert!(validate_description(&"x".repeat(MAX_DESCRIPTION_CHARS + 1)).is_err());
    }

    #[test]
    fn builds_curated_list_records() {
        let record = list_record_value("Friends", Some("People"), CURATELIST_PURPOSE).unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.graph.list");
        assert_eq!(json["purpose"], "app.bsky.graph.defs#curatelist");
        assert_eq!(json["name"], "Friends");
        assert_eq!(json["description"], "People");
        assert!(json["createdAt"].is_string());

        let minimal =
            serde_json::to_value(list_record_value("Solo", None, CURATELIST_PURPOSE).unwrap())
                .unwrap();
        assert!(minimal.get("description").is_none());

        let modlist =
            serde_json::to_value(list_record_value("Muted", None, MODLIST_PURPOSE).unwrap())
                .unwrap();
        assert_eq!(modlist["purpose"], "app.bsky.graph.defs#modlist");
        assert_eq!(
            resolve_list_purpose(Some("modlist")).unwrap(),
            MODLIST_PURPOSE
        );
        assert_eq!(resolve_list_purpose(None).unwrap(), CURATELIST_PURPOSE);
        assert!(resolve_list_purpose(Some("other")).is_err());
    }
}
