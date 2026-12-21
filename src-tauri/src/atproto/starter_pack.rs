use atrium_api::app::bsky::graph::defs::{StarterPackView, StarterPackViewBasic};
use atrium_api::app::bsky::graph::get_actor_starter_packs;
use atrium_api::app::bsky::graph::get_list;
use atrium_api::app::bsky::graph::get_starter_pack;
use atrium_api::app::bsky::graph::search_starter_packs;
use atrium_api::app::bsky::graph::starterpack::RecordData as StarterPackRecord;
use atrium_api::com::atproto::repo::{create_record, delete_record};
use atrium_api::types::string::{Datetime, Nsid};
use atrium_api::types::{Object, TryFromUnknown, TryIntoUnknown, Unknown};
use serde::Serialize;

use crate::atproto::actions::{add_list_member, create_list, follow_actor};
use crate::atproto::social::{ActorFeedSummary, ActorSummary, map_actor_summary, parse_actor};
use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

/// Compact starter pack card for profile tabs and pickers.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterPackSummary {
    pub uri: String,
    pub cid: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub creator_handle: String,
    pub creator_did: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_all_time_count: Option<usize>,
}

/// Starter pack detail with its member page and sample feeds.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StarterPackDetail {
    pub uri: String,
    pub cid: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub creator_handle: String,
    pub creator_did: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_all_time_count: Option<usize>,
    pub members: Vec<ActorSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_cursor: Option<String>,
    pub feeds: Vec<ActorFeedSummary>,
}

/// Result of creating a starter pack from a new curated list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedStarterPack {
    pub uri: String,
    pub list_uri: String,
    pub added: usize,
    pub failed: Vec<String>,
}

/// Result of following everyone in a starter pack.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FollowStarterPackResult {
    pub followed: usize,
    pub already_following: usize,
    pub failed: usize,
    pub total: usize,
}

fn clean_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn cid_string(cid: &atrium_api::types::string::Cid) -> String {
    serde_json::to_value(cid)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn parse_record(view: &StarterPackView) -> Result<StarterPackRecord, AppError> {
    StarterPackRecord::try_from_unknown(view.data.record.clone())
        .map_err(|error| AppError::Timeline(error.to_string()))
}

fn creator_fields(
    creator: &atrium_api::app::bsky::actor::defs::ProfileViewBasic,
) -> (String, String, Option<String>, Option<String>) {
    let Object { data, .. } = creator;
    (
        data.handle.as_str().to_string(),
        data.did.as_ref().to_string(),
        clean_text(data.display_name.clone()),
        data.avatar.clone().filter(|url| is_http_url(url)),
    )
}

fn summary_from_basic(view: StarterPackViewBasic) -> Option<StarterPackSummary> {
    let Object { data, .. } = view;
    let record = StarterPackRecord::try_from_unknown(data.record).ok()?;
    let (creator_handle, creator_did, creator_name, creator_avatar) = creator_fields(&data.creator);
    Some(StarterPackSummary {
        uri: data.uri,
        cid: cid_string(&data.cid),
        name: record.name.trim().to_string(),
        description: clean_text(record.description),
        creator_handle,
        creator_did,
        creator_name,
        creator_avatar,
        list_uri: Some(record.list),
        list_item_count: data.list_item_count,
        joined_all_time_count: data.joined_all_time_count,
    })
}

/// Fetch the active account's starter packs.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when the actor is invalid, or
/// [`AppError::Timeline`] when the request fails.
pub async fn fetch_actor_starter_packs(
    agent: &ViewerAgent,
    actor: &str,
) -> Result<Vec<StarterPackSummary>, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Profile)?;
    let output = agent
        .get_actor_starter_packs(
            get_actor_starter_packs::ParametersData {
                actor,
                cursor: None,
                limit: None,
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .starter_packs
        .into_iter()
        .filter_map(summary_from_basic)
        .collect())
}

/// Search starter packs by query text.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the query is invalid or the request fails.
pub async fn search_starter_packs(
    agent: &ViewerAgent,
    query: &str,
) -> Result<Vec<StarterPackSummary>, AppError> {
    let query = query.trim();
    if query.is_empty() || query.chars().count() > 100 {
        return Err(AppError::Timeline("invalid starter pack query".into()));
    }
    let output = agent
        .search_starter_packs(
            search_starter_packs::ParametersData {
                cursor: None,
                limit: None,
                q: query.to_string(),
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .starter_packs
        .into_iter()
        .filter_map(summary_from_basic)
        .collect())
}

/// Fetch a starter pack with its member page and feeds.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
#[expect(
    clippy::too_many_lines,
    reason = "Starter pack detail resolves members, feeds, and record metadata together"
)]
pub async fn fetch_starter_pack(
    agent: &ViewerAgent,
    uri: &str,
) -> Result<StarterPackDetail, AppError> {
    let uri = uri.trim().to_string();
    if !uri.starts_with("at://") {
        return Err(AppError::Timeline("invalid starter pack URI".into()));
    }
    let output = agent
        .get_starter_pack(
            get_starter_pack::ParametersData {
                starter_pack: uri.clone(),
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    let pack = output.starter_pack;
    let record = parse_record(&pack)?;
    let Object { data, .. } = pack;
    let (creator_handle, creator_did, creator_name, creator_avatar) = creator_fields(&data.creator);
    let list_uri = if record.list.trim().is_empty() {
        None
    } else {
        Some(record.list.clone())
    };

    let mut members = Vec::new();
    let mut members_cursor = None;
    if let Some(list) = list_uri.clone() {
        match agent
            .get_list(
                get_list::ParametersData {
                    list,
                    cursor: None,
                    limit: None,
                }
                .into(),
            )
            .await
        {
            Ok(list_page) => {
                members = list_page
                    .items
                    .into_iter()
                    .map(|item| {
                        let Object { data, .. } = item;
                        map_actor_summary(data.subject)
                    })
                    .collect();
                members_cursor = list_page.cursor;
            }
            Err(_) => {
                // Fall back to the sample embedded in the starter pack view.
                if let Some(sample) = data.list_items_sample {
                    members = sample
                        .into_iter()
                        .map(|item| {
                            let Object { data, .. } = item;
                            map_actor_summary(data.subject)
                        })
                        .collect();
                }
            }
        }
    }

    let mut feeds = Vec::new();
    if let Some(feed_uris) = record.feeds {
        let uris: Vec<String> = feed_uris.into_iter().map(|item| item.data.uri).collect();
        if !uris.is_empty() {
            if let Ok(generators) = agent
                .get_feed_generators(
                    atrium_api::app::bsky::feed::get_feed_generators::ParametersData {
                        feeds: uris,
                    }
                    .into(),
                )
                .await
            {
                feeds = generators
                    .feeds
                    .into_iter()
                    .map(|feed| {
                        let Object { data, .. } = feed;
                        ActorFeedSummary {
                            uri: data.uri,
                            title: data.display_name.trim().to_string(),
                            description: clean_text(data.description),
                            avatar: data.avatar.filter(|url| is_http_url(url)),
                            creator_handle: Some(data.creator.data.handle.as_str().to_string()),
                            like_count: data.like_count,
                        }
                    })
                    .collect();
            } else {
                // Feed generators are supplementary; keep the pack usable.
            }
        }
    }

    let list_item_count = data.list.as_ref().and_then(|list| {
        let Object { data: list, .. } = list;
        list.list_item_count
    });

    Ok(StarterPackDetail {
        uri: data.uri,
        cid: cid_string(&data.cid),
        name: record.name.trim().to_string(),
        description: clean_text(record.description),
        creator_handle,
        creator_did,
        creator_name,
        creator_avatar,
        list_uri,
        list_item_count,
        joined_all_time_count: data.joined_all_time_count,
        members,
        members_cursor,
        feeds,
    })
}

async fn collect_pack_members(
    agent: &ViewerAgent,
    list_uri: &str,
) -> Result<Vec<(String, bool)>, AppError> {
    let mut result = Vec::new();
    let mut cursor: Option<String> = None;
    let mut pages = 0usize;
    loop {
        let page = agent
            .get_list(
                get_list::ParametersData {
                    list: list_uri.to_string(),
                    cursor: cursor.clone(),
                    limit: None,
                }
                .into(),
            )
            .await
            .map_err(AppError::Timeline)?;
        for item in page.items {
            let Object { data, .. } = item;
            let Object { data: subject, .. } = data.subject;
            let following = subject
                .viewer
                .as_ref()
                .and_then(|viewer| viewer.data.following.as_ref())
                .is_some();
            result.push((subject.did.as_ref().to_string(), following));
        }
        pages += 1;
        match page.cursor {
            Some(next) if !next.is_empty() && pages < 10 => cursor = Some(next),
            _ => break,
        }
    }
    Ok(result)
}

pub(super) fn build_starter_pack_record(
    name: &str,
    description: Option<&str>,
    list_uri: &str,
) -> Result<Unknown, String> {
    let mut value = serde_json::json!({
        "$type": "app.bsky.graph.starterpack",
        "name": name,
        "list": list_uri,
        "createdAt": Datetime::now().as_str(),
    });
    if let Some(description) = description {
        value["description"] = serde_json::Value::String(description.to_string());
    }
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Create a starter pack and its curated member list.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when validation, list creation, or record
/// creation fails.
pub async fn create_starter_pack(
    agent: &ViewerAgent,
    name: &str,
    description: &str,
    members: &[String],
) -> Result<CreatedStarterPack, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(AppError::Timeline("invalid starter pack name".into()));
    }
    let description = description.trim();
    if description.chars().count() > 3000 {
        return Err(AppError::Timeline(
            "starter pack description is too long".into(),
        ));
    }
    let description = (!description.is_empty()).then_some(description);
    let list_uri = create_list(agent, name, description.unwrap_or(""), None).await?;
    let mut added = 0usize;
    let mut failed = Vec::new();
    for raw in members {
        let member = raw.trim();
        if member.is_empty() {
            continue;
        }
        match add_list_member(agent, &list_uri, member).await {
            Ok(_) => added += 1,
            Err(error) => failed.push(format!("{member}: {}", error.detail().unwrap_or("failed"))),
        }
    }
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let record =
        build_starter_pack_record(name, description, &list_uri).map_err(AppError::Timeline)?;
    let collection = Nsid::new("app.bsky.graph.starterpack".into())
        .map_err(|error| AppError::Timeline(error.into()))?;
    let input = create_record::InputData {
        collection,
        record,
        repo: repo.clone().into(),
        rkey: None,
        swap_commit: None,
        validate: None,
    };
    match agent.create_record(input.into()).await {
        Ok(output) => Ok(CreatedStarterPack {
            uri: output.uri,
            list_uri,
            added,
            failed,
        }),
        Err(error) => {
            if let Ok((repo_ref, collection, rkey)) =
                crate::atproto::actions::parse_at_uri(&list_uri)
            {
                let _ = agent
                    .delete_record(
                        delete_record::InputData {
                            collection,
                            repo: repo_ref,
                            rkey,
                            swap_commit: None,
                            swap_record: None,
                        }
                        .into(),
                    )
                    .await;
            }
            Err(AppError::Timeline(error))
        }
    }
}

/// Delete a starter pack record owned by the active account.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the URI is invalid, does not belong to
/// the active account, or the delete fails.
pub async fn delete_starter_pack(agent: &ViewerAgent, uri: &str) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, rkey) =
        crate::atproto::actions::parse_at_uri(uri).map_err(AppError::Timeline)?;
    if repo.as_ref() != did.as_str() {
        return Err(AppError::Timeline(
            "record does not belong to the active account".into(),
        ));
    }
    if collection.as_str() != "app.bsky.graph.starterpack" {
        return Err(AppError::Timeline("unexpected record collection".into()));
    }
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
        .map_err(AppError::Timeline)?;
    Ok(())
}

/// Follow every actor in a starter pack who is not already followed.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the starter pack or its list cannot be
/// loaded.
pub async fn follow_starter_pack(
    agent: &ViewerAgent,
    uri: &str,
) -> Result<FollowStarterPackResult, AppError> {
    let uri = uri.trim().to_string();
    if !uri.starts_with("at://") {
        return Err(AppError::Timeline("invalid starter pack URI".into()));
    }
    let output = agent
        .get_starter_pack(get_starter_pack::ParametersData { starter_pack: uri }.into())
        .await
        .map_err(AppError::Timeline)?;
    let record = parse_record(&output.starter_pack)?;
    if record.list.trim().is_empty() {
        return Ok(FollowStarterPackResult {
            followed: 0,
            already_following: 0,
            failed: 0,
            total: 0,
        });
    }
    let my_did = agent.did().await.map(|did| did.as_ref().to_string());
    let members = collect_pack_members(agent, &record.list).await?;
    let total = members.len();
    let mut followed = 0usize;
    let mut already_following = 0usize;
    let mut failed = 0usize;
    for (did, following) in members {
        if following || Some(did.as_str()) == my_did.as_deref() {
            already_following += 1;
            continue;
        }
        match follow_actor(agent, &did).await {
            Ok(_) => followed += 1,
            Err(_) => failed += 1,
        }
    }
    Ok(FollowStarterPackResult {
        followed,
        already_following,
        failed,
        total,
    })
}
