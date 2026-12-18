use atrium_api::app::bsky::actor::defs::ProfileView;
use atrium_api::app::bsky::graph::{get_blocks, get_mutes, mute_actor, unmute_actor};
use atrium_api::com::atproto::repo::create_record;
use atrium_api::types::string::{Datetime, Did, Nsid};
use atrium_api::types::{Object, TryIntoUnknown, Unknown};
use serde::Serialize;

use crate::atproto::social::{ActorSummary, fetch_profile, map_actor_summary, parse_actor};
use crate::atproto::timeline::is_http_url;
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const BLOCK_COLLECTION: &str = "app.bsky.graph.block";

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
