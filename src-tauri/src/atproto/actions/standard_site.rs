use atrium_api::com::atproto::repo::create_record;
use atrium_api::types::string::{Datetime, Nsid};
use atrium_api::types::{TryIntoUnknown, Unknown};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

use super::{delete_own_record, parse_at_uri};

const STANDARD_DOCUMENT_COLLECTION: &str = "site.standard.document";
const STANDARD_PUBLICATION_COLLECTION: &str = "site.standard.publication";
const STANDARD_RECOMMEND_COLLECTION: &str = "site.standard.graph.recommend";
const STANDARD_SUBSCRIPTION_COLLECTION: &str = "site.standard.graph.subscription";

fn standard_site_graph_collection(publication: bool) -> &'static str {
    if publication {
        STANDARD_SUBSCRIPTION_COLLECTION
    } else {
        STANDARD_RECOMMEND_COLLECTION
    }
}

pub(super) fn build_standard_site_record(
    publication: bool,
    subject_uri: &str,
) -> Result<Unknown, String> {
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
