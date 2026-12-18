use atrium_api::app::bsky::actor::defs::ProfileView;
use atrium_api::app::bsky::graph::{
    get_blocks, get_list_blocks, get_list_mutes, get_lists, get_mutes, mute_actor, mute_actor_list,
    unmute_actor, unmute_actor_list,
};
use atrium_api::com::atproto::repo::create_record;
use atrium_api::types::string::{AtIdentifier, Datetime, Did, Nsid};
use atrium_api::types::{Object, TryIntoUnknown, Unknown};
use serde::Serialize;

use crate::atproto::social::{ActorSummary, fetch_profile, map_actor_summary, parse_actor};
use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const BLOCK_COLLECTION: &str = "app.bsky.graph.block";
const LISTBLOCK_COLLECTION: &str = "app.bsky.graph.listblock";
const MODLIST_PURPOSE: &str = "app.bsky.graph.defs#modlist";

/// A moderation list owned by or subscribed by the active account.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModerationListSummary {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<usize>,
    pub muted: bool,
    pub blocked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_handle: Option<String>,
}

fn summary_from_list_view(
    list: atrium_api::app::bsky::graph::defs::ListView,
) -> Option<ModerationListSummary> {
    let Object { data, .. } = list;
    if data.purpose != MODLIST_PURPOSE {
        return None;
    }
    let (muted, block_uri) = match data.viewer {
        Some(viewer) => {
            let Object { data: viewer, .. } = viewer;
            (viewer.muted.unwrap_or(false), viewer.blocked)
        }
        None => (false, None),
    };
    Some(ModerationListSummary {
        uri: data.uri,
        name: data.name,
        description: data
            .description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
        list_item_count: data.list_item_count,
        muted,
        blocked: block_uri.is_some(),
        block_uri,
        creator_handle: Some(data.creator.data.handle.as_str().to_string()),
    })
}

fn merge_list_summary(
    summaries: &mut Vec<ModerationListSummary>,
    mut summary: ModerationListSummary,
) {
    if let Some(existing) = summaries.iter_mut().find(|item| item.uri == summary.uri) {
        existing.name = summary.name;
        existing.description = summary.description;
        existing.list_item_count = summary.list_item_count;
        existing.creator_handle = summary.creator_handle;
        existing.muted = existing.muted || summary.muted;
        existing.blocked = existing.blocked || summary.blocked;
        if existing.block_uri.is_none() {
            existing.block_uri = summary.block_uri.take();
        }
        return;
    }
    summaries.push(summary);
}

/// Fetch moderation lists owned by, muted by, or blocked by the active account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the session is unavailable or a request fails.
pub async fn fetch_moderation_lists(
    agent: &ViewerAgent,
) -> Result<Vec<ModerationListSummary>, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let mut summaries: Vec<ModerationListSummary> = Vec::new();

    let mut cursor: Option<String> = None;
    loop {
        let params = get_lists::ParametersData {
            actor: AtIdentifier::from(did.clone()),
            cursor: cursor.clone(),
            limit: None,
            purposes: Some(vec![MODLIST_PURPOSE.to_string()]),
        };
        let output = agent
            .get_lists(params.into())
            .await
            .map_err(AppError::Moderation)?;
        for list in output.lists {
            if let Some(summary) = summary_from_list_view(list) {
                merge_list_summary(&mut summaries, summary);
            }
        }
        match output.cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => break,
        }
    }

    let mut cursor: Option<String> = None;
    loop {
        let params = get_list_mutes::ParametersData {
            cursor: cursor.clone(),
            limit: None,
        };
        let output = agent
            .get_list_mutes(params.into())
            .await
            .map_err(AppError::Moderation)?;
        for list in output.lists {
            if let Some(mut summary) = summary_from_list_view(list) {
                summary.muted = true;
                merge_list_summary(&mut summaries, summary);
            }
        }
        match output.cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => break,
        }
    }

    let mut cursor: Option<String> = None;
    loop {
        let params = get_list_blocks::ParametersData {
            cursor: cursor.clone(),
            limit: None,
        };
        let output = agent
            .get_list_blocks(params.into())
            .await
            .map_err(AppError::Moderation)?;
        for list in output.lists {
            if let Some(mut summary) = summary_from_list_view(list) {
                summary.blocked = true;
                merge_list_summary(&mut summaries, summary);
            }
        }
        match output.cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => break,
        }
    }

    Ok(summaries)
}

fn validate_list_uri(list_uri: &str) -> Result<String, String> {
    let trimmed = list_uri.trim();
    let rest = trimmed
        .strip_prefix("at://")
        .ok_or_else(|| "invalid list URI".to_string())?;
    if trimmed.len() > 2048 || rest.split('/').count() != 3 || rest.split('/').any(str::is_empty) {
        return Err("invalid list URI".into());
    }
    Ok(trimmed.to_string())
}

/// Mute all accounts in a moderation list.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the URI is invalid or the request fails.
pub async fn mute_list(agent: &ViewerAgent, list_uri: &str) -> Result<(), AppError> {
    let list = validate_list_uri(list_uri).map_err(AppError::Moderation)?;
    let input = mute_actor_list::InputData { list };
    agent
        .mute_actor_list(input.into())
        .await
        .map_err(AppError::Moderation)
}

/// Remove the mute on a moderation list.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the URI is invalid or the request fails.
pub async fn unmute_list(agent: &ViewerAgent, list_uri: &str) -> Result<(), AppError> {
    let list = validate_list_uri(list_uri).map_err(AppError::Moderation)?;
    let input = unmute_actor_list::InputData { list };
    agent
        .unmute_actor_list(input.into())
        .await
        .map_err(AppError::Moderation)
}

/// Block all accounts in a moderation list.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the URI is invalid or the record cannot be created.
pub async fn block_list(agent: &ViewerAgent, list_uri: &str) -> Result<String, AppError> {
    let list = validate_list_uri(list_uri).map_err(AppError::Moderation)?;
    let value = serde_json::json!({
        "$type": LISTBLOCK_COLLECTION,
        "subject": list,
        "createdAt": Datetime::now().as_str(),
    });
    let record: Unknown = value
        .try_into_unknown()
        .map_err(|error| AppError::Moderation(error.to_string()))?;
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection = Nsid::new(LISTBLOCK_COLLECTION.into())
        .map_err(|error| AppError::Moderation(error.into()))?;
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
        .map_err(AppError::Moderation)?;
    Ok(output.uri)
}

/// Delete the active account's list block record.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the record cannot be deleted.
pub async fn unblock_list(agent: &ViewerAgent, block_uri: &str) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let rest = block_uri
        .strip_prefix("at://")
        .ok_or_else(|| AppError::Moderation("invalid list block record URI".into()))?;
    let mut parts = rest.split('/');
    let repo = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid list block record URI".into()))?;
    let collection = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid list block record URI".into()))?
        .parse::<Nsid>()
        .map_err(|_| AppError::Moderation("invalid list block record URI".into()))?;
    let rkey = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid list block record URI".into()))?
        .parse()
        .map_err(|_| AppError::Moderation("invalid list block record URI".into()))?;
    if parts.next().is_some() || repo != did.as_str() || collection.as_str() != LISTBLOCK_COLLECTION
    {
        return Err(AppError::Moderation(
            "record does not belong to the active account".into(),
        ));
    }
    let input = atrium_api::com::atproto::repo::delete_record::InputData {
        collection,
        repo: did.into(),
        rkey,
        swap_commit: None,
        swap_record: None,
    };
    agent
        .delete_record(input.into())
        .await
        .map_err(AppError::Moderation)
}

/// Someone the active account has blocked, with the block record to delete.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockedActor {
    #[serde(flatten)]
    pub actor: ActorSummary,
    pub block_uri: String,
}

/// Mute an actor for the active account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the request fails.
pub async fn mute_actor(agent: &ViewerAgent, actor: &str) -> Result<(), AppError> {
    let actor = parse_actor(actor).map_err(AppError::Moderation)?;
    let input = mute_actor::InputData {
        actor,
        only_quoteposts: None,
        only_reposts: None,
    };
    agent
        .mute_actor(input.into())
        .await
        .map_err(AppError::Moderation)
}

/// Remove a mute for the active account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the request fails.
pub async fn unmute_actor(agent: &ViewerAgent, actor: &str) -> Result<(), AppError> {
    let actor = parse_actor(actor).map_err(AppError::Moderation)?;
    let input = unmute_actor::InputData { actor };
    agent
        .unmute_actor(input.into())
        .await
        .map_err(AppError::Moderation)
}

/// List every actor muted by the active account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the request fails.
pub async fn list_mutes(agent: &ViewerAgent) -> Result<Vec<ActorSummary>, AppError> {
    let mut cursor = None;
    let mut actors = Vec::new();
    loop {
        let params = get_mutes::ParametersData {
            cursor: cursor.clone(),
            limit: None,
        };
        let output = agent
            .get_mutes(params.into())
            .await
            .map_err(AppError::Moderation)?;
        actors.extend(output.mutes.into_iter().map(map_actor_summary));
        match output.cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => break,
        }
    }
    Ok(actors)
}

fn build_block_record(did: &str) -> Result<Unknown, String> {
    let subject = did.parse::<Did>().map_err(|_| "invalid DID".to_string())?;
    let value = serde_json::json!({
        "$type": BLOCK_COLLECTION,
        "subject": subject.as_str(),
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Block an actor, returning the block record URI. If already blocking, returns
/// the existing block record URI without creating a duplicate.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the DID is invalid or the record
/// cannot be created.
pub async fn block_actor(agent: &ViewerAgent, did: &str) -> Result<String, AppError> {
    let existing = fetch_profile(agent, did).await.map_err(|error| {
        AppError::Moderation(
            error
                .detail()
                .unwrap_or("failed to load profile")
                .to_string(),
        )
    })?;
    if let Some(block_uri) = existing.blocking {
        return Ok(block_uri);
    }
    let record = build_block_record(did).map_err(AppError::Moderation)?;
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(BLOCK_COLLECTION.into()).map_err(|error| AppError::Moderation(error.into()))?;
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
        .map_err(AppError::Moderation)?;
    Ok(output.uri)
}

/// Delete the active account's block record.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the record cannot be deleted.
pub async fn unblock_actor(agent: &ViewerAgent, block_uri: &str) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let rest = block_uri
        .strip_prefix("at://")
        .ok_or_else(|| AppError::Moderation("invalid block record URI".into()))?;
    let mut parts = rest.split('/');
    let repo = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid block record URI".into()))?;
    let collection = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid block record URI".into()))?
        .parse::<Nsid>()
        .map_err(|_| AppError::Moderation("invalid block record URI".into()))?;
    let rkey = parts
        .next()
        .ok_or_else(|| AppError::Moderation("invalid block record URI".into()))?
        .parse()
        .map_err(|_| AppError::Moderation("invalid block record URI".into()))?;
    if parts.next().is_some() || repo != did.as_str() || collection.as_str() != BLOCK_COLLECTION {
        return Err(AppError::Moderation(
            "record does not belong to the active account".into(),
        ));
    }
    let input = atrium_api::com::atproto::repo::delete_record::InputData {
        collection,
        repo: did.into(),
        rkey,
        swap_commit: None,
        swap_record: None,
    };
    agent
        .delete_record(input.into())
        .await
        .map_err(AppError::Moderation)
}

fn map_blocked(profile: ProfileView) -> Option<BlockedActor> {
    let Object { data: profile, .. } = profile;
    let verified = profile
        .verification
        .is_some_and(|verification| verification.data.verified_status == "valid");
    let block_uri = profile.viewer.and_then(|viewer| {
        let Object { data: viewer, .. } = viewer;
        viewer.blocking
    })?;
    Some(BlockedActor {
        actor: ActorSummary {
            did: profile.did.as_ref().to_string(),
            handle: profile.handle.as_ref().to_string(),
            display_name: profile.display_name,
            avatar: profile.avatar.filter(|url| is_http_url(url)),
            description: profile.description,
            verified,
        },
        block_uri,
    })
}

/// List every actor blocked by the active account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the request fails.
pub async fn list_blocks(agent: &ViewerAgent) -> Result<Vec<BlockedActor>, AppError> {
    let mut cursor = None;
    let mut blocks = Vec::new();
    loop {
        let params = get_blocks::ParametersData {
            cursor: cursor.clone(),
            limit: None,
        };
        let output = agent
            .get_blocks(params.into())
            .await
            .map_err(AppError::Moderation)?;
        blocks.extend(output.blocks.into_iter().filter_map(map_blocked));
        match output.cursor {
            Some(next) if !next.is_empty() => cursor = Some(next),
            _ => break,
        }
    }
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK_URI: &str = "at://did:plc:alice/app.bsky.graph.block/block1";

    #[test]
    fn maps_and_merges_moderation_lists() {
        let list: atrium_api::app::bsky::graph::defs::ListView =
            serde_json::from_value(serde_json::json!({
                "uri": "at://did:plc:me/app.bsky.graph.list/1",
                "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                "creator": { "did": "did:plc:me", "handle": "me.test" },
                "name": "Spam",
                "description": " Spam accounts ",
                "purpose": "app.bsky.graph.defs#modlist",
                "indexedAt": "2026-01-01T00:00:00.000Z",
                "listItemCount": 3,
                "viewer": {
                    "muted": true,
                    "blocked": "at://did:plc:me/app.bsky.graph.listblock/1"
                }
            }))
            .unwrap();
        let summary = summary_from_list_view(list).expect("modlist");
        assert_eq!(summary.name, "Spam");
        assert_eq!(summary.description.as_deref(), Some("Spam accounts"));
        assert_eq!(summary.list_item_count, Some(3));
        assert!(summary.muted);
        assert!(summary.blocked);
        assert_eq!(
            summary.block_uri.as_deref(),
            Some("at://did:plc:me/app.bsky.graph.listblock/1")
        );

        let mut merged = vec![ModerationListSummary {
            uri: summary.uri.clone(),
            name: "Old".into(),
            description: None,
            list_item_count: None,
            muted: false,
            blocked: false,
            block_uri: None,
            creator_handle: Some("me.test".into()),
        }];
        merge_list_summary(&mut merged, summary);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].name, "Spam");
        assert!(merged[0].muted);
        assert!(merged[0].blocked);

        assert!(validate_list_uri("at://did:plc:me/app.bsky.graph.list/1").is_ok());
        assert!(validate_list_uri("https://example.com").is_err());
    }

    #[test]
    fn builds_block_records_with_subject_did() {
        let record = build_block_record("did:plc:bob").unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.graph.block");
        assert_eq!(json["subject"], "did:plc:bob");
        assert!(json["createdAt"].is_string());
        assert!(build_block_record("bob.test").is_err());
    }

    #[test]
    fn maps_blocked_profiles_with_block_record_uris() {
        let profile: ProfileView = serde_json::from_value(serde_json::json!({
            "did": "did:plc:bob",
            "handle": "bob.test",
            "displayName": "Bob",
            "avatar": "https://cdn.example/avatar.png",
            "viewer": { "blocking": BLOCK_URI }
        }))
        .unwrap();
        let blocked = map_blocked(profile).unwrap();
        assert_eq!(blocked.block_uri, BLOCK_URI);
        assert_eq!(blocked.actor.did, "did:plc:bob");
        assert_eq!(blocked.actor.handle, "bob.test");
        assert_eq!(blocked.actor.display_name.as_deref(), Some("Bob"));

        let without_viewer: ProfileView = serde_json::from_value(serde_json::json!({
            "did": "did:plc:bob",
            "handle": "bob.test"
        }))
        .unwrap();
        assert!(map_blocked(without_viewer).is_none());
    }
}
