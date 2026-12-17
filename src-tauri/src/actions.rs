use atrium_api::app::bsky::bookmark::{create_bookmark, delete_bookmark};
use atrium_api::com::atproto::repo::{create_record, delete_record};
use atrium_api::types::string::{AtIdentifier, Cid, Datetime, Did, Nsid, RecordKey};
use atrium_api::types::{TryIntoUnknown, Unknown};

use crate::error::AppError;
use crate::viewer::ViewerAgent;

const POST_COLLECTION: &str = "app.bsky.feed.post";
const FOLLOW_COLLECTION: &str = "app.bsky.graph.follow";
const STANDARD_DOCUMENT_COLLECTION: &str = "site.standard.document";
const STANDARD_PUBLICATION_COLLECTION: &str = "site.standard.publication";
const STANDARD_RECOMMEND_COLLECTION: &str = "site.standard.graph.recommend";
const STANDARD_SUBSCRIPTION_COLLECTION: &str = "site.standard.graph.subscription";

pub(crate) fn parse_at_uri(uri: &str) -> Result<(AtIdentifier, Nsid, RecordKey), String> {
    let rest = uri.strip_prefix("at://").ok_or("invalid AT URI")?;
    if rest.len() > 2048 || rest.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("invalid AT URI".into());
    }
    let mut parts = rest.split('/');
    let repo = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<AtIdentifier>()
        .map_err(|_| "invalid AT URI authority".to_string())?;
    let collection = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<Nsid>()
        .map_err(|_| "invalid AT URI collection".to_string())?;
    let rkey = parts
        .next()
        .ok_or("invalid AT URI")?
        .parse::<RecordKey>()
        .map_err(|_| "invalid AT URI record key".to_string())?;
    if parts.next().is_some() {
        return Err("invalid AT URI".into());
    }
    Ok((repo, collection, rkey))
}

fn validate_post_uri(uri: &str) -> Result<(), String> {
    let (_, collection, _) = parse_at_uri(uri)?;
    if collection.as_str() != POST_COLLECTION {
        return Err("unsupported record collection".into());
    }
    Ok(())
}

fn build_subject_record(
    record_type: &str,
    post_uri: &str,
    post_cid: &str,
) -> Result<Unknown, String> {
    validate_post_uri(post_uri)?;
    post_cid
        .parse::<Cid>()
        .map_err(|_| "invalid post CID".to_string())?;
    let value = serde_json::json!({
        "$type": record_type,
        "subject": {
            "uri": post_uri,
            "cid": post_cid,
        },
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

fn own_record_target(
    record_uri: &str,
    expected_collection: &str,
    did: &Did,
) -> Result<(Nsid, RecordKey), String> {
    let (repo, collection, rkey) = parse_at_uri(record_uri)?;
    if repo.as_ref() != did.as_str() {
        return Err("record does not belong to the active account".into());
    }
    if collection.as_str() != expected_collection {
        return Err("unexpected record collection".into());
    }
    Ok((collection, rkey))
}

async fn create_subject_record(
    agent: &ViewerAgent,
    collection: &str,
    record_type: &str,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let record =
        build_subject_record(record_type, post_uri, post_cid).map_err(AppError::PostAction)?;
    let collection =
        Nsid::new(collection.into()).map_err(|error| AppError::PostAction(error.into()))?;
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
        .map_err(AppError::PostAction)?;
    Ok(output.uri)
}

async fn delete_own_record(
    agent: &ViewerAgent,
    record_uri: &str,
    expected_collection: &str,
) -> Result<(), AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (collection, rkey) =
        own_record_target(record_uri, expected_collection, &did).map_err(AppError::PostAction)?;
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
        .map_err(AppError::PostAction)
}

/// Like a post, returning the new like record URI.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be created.
pub async fn like_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    create_subject_record(
        agent,
        "app.bsky.feed.like",
        "app.bsky.feed.like",
        post_uri,
        post_cid,
    )
    .await
}

/// Remove the active account's like record.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be deleted.
pub async fn unlike_post(agent: &ViewerAgent, like_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, like_uri, "app.bsky.feed.like").await
}

/// Repost a post, returning the new repost record URI.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be created.
pub async fn repost_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<String, AppError> {
    create_subject_record(
        agent,
        "app.bsky.feed.repost",
        "app.bsky.feed.repost",
        post_uri,
        post_cid,
    )
    .await
}

/// Remove the active account's repost record.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the record cannot be deleted.
pub async fn unrepost_post(agent: &ViewerAgent, repost_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, repost_uri, "app.bsky.feed.repost").await
}

/// Bookmark a post for the active account.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the bookmark cannot be created.
pub async fn bookmark_post(
    agent: &ViewerAgent,
    post_uri: &str,
    post_cid: &str,
) -> Result<(), AppError> {
    validate_post_uri(post_uri).map_err(AppError::PostAction)?;
    let cid = post_cid
        .parse::<Cid>()
        .map_err(|_| AppError::PostAction("invalid post CID".into()))?;
    let input = create_bookmark::InputData {
        cid,
        uri: post_uri.to_string(),
    };
    agent
        .create_bookmark(input.into())
        .await
        .map_err(AppError::PostAction)
}

/// Remove a bookmark for the active account.
///
/// # Errors
///
/// Returns [`AppError::PostAction`] when the bookmark cannot be deleted.
pub async fn unbookmark_post(agent: &ViewerAgent, post_uri: &str) -> Result<(), AppError> {
    validate_post_uri(post_uri).map_err(AppError::PostAction)?;
    let input = delete_bookmark::InputData {
        uri: post_uri.to_string(),
    };
    agent
        .delete_bookmark(input.into())
        .await
        .map_err(AppError::PostAction)
}

fn standard_site_graph_collection(publication: bool) -> &'static str {
    if publication {
        STANDARD_SUBSCRIPTION_COLLECTION
    } else {
        STANDARD_RECOMMEND_COLLECTION
    }
}

fn build_standard_site_record(publication: bool, subject_uri: &str) -> Result<Unknown, String> {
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

fn build_follow_record(subject: &str) -> Result<Unknown, String> {
    let subject = subject
        .parse::<Did>()
        .map_err(|_| "invalid DID".to_string())?;
    let value = serde_json::json!({
        "$type": FOLLOW_COLLECTION,
        "subject": subject.as_str(),
        "createdAt": Datetime::now().as_str(),
    });
    value.try_into_unknown().map_err(|error| error.to_string())
}

/// Follow an actor, returning the new follow record URI.
///
/// # Errors
///
/// Returns [`AppError::Follow`] when the DID is invalid or the record cannot be
/// created.
pub async fn follow_actor(agent: &ViewerAgent, did: &str) -> Result<String, AppError> {
    let record = build_follow_record(did).map_err(AppError::Follow)?;
    let repo = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let collection =
        Nsid::new(FOLLOW_COLLECTION.into()).map_err(|error| AppError::Follow(error.into()))?;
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
        .map_err(AppError::Follow)?;
    Ok(output.uri)
}

/// Remove the active account's follow record.
///
/// # Errors
///
/// Returns [`AppError::Follow`] when the record cannot be deleted.
pub async fn unfollow_actor(agent: &ViewerAgent, follow_uri: &str) -> Result<(), AppError> {
    delete_own_record(agent, follow_uri, FOLLOW_COLLECTION)
        .await
        .map_err(|error| match error {
            AppError::PostAction(detail) => AppError::Follow(detail),
            other => other,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST_URI: &str = "at://did:plc:alice/app.bsky.feed.post/abc";
    const POST_CID: &str = "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku";

    #[test]
    fn parses_at_uris_strictly() {
        assert!(parse_at_uri(POST_URI).is_ok());
        assert!(parse_at_uri("https://example.com/post").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/abc/extra").is_err());
        assert!(parse_at_uri("at://did:plc:alice/app.bsky.feed.post/a b").is_err());
    }

    #[test]
    fn builds_subject_records_with_type_and_subject() {
        let record = build_subject_record("app.bsky.feed.like", POST_URI, POST_CID).unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.feed.like");
        assert_eq!(json["subject"]["uri"], POST_URI);
        assert_eq!(json["subject"]["cid"], POST_CID);
        assert!(json["createdAt"].is_string());
    }

    #[test]
    fn rejects_wrong_subject_and_cid() {
        assert!(build_subject_record("app.bsky.feed.like", POST_URI, "not-a-cid").is_err());
        assert!(
            build_subject_record(
                "app.bsky.feed.like",
                "at://did:plc:alice/app.bsky.graph.follow/abc",
                POST_CID
            )
            .is_err()
        );
    }

    #[test]
    fn builds_standard_site_reaction_records() {
        let document =
            build_standard_site_record(false, "at://did:plc:alice/site.standard.document/post-1")
                .unwrap();
        let json = serde_json::to_value(document).unwrap();
        assert_eq!(json["$type"], "site.standard.graph.recommend");
        assert_eq!(
            json["document"],
            "at://did:plc:alice/site.standard.document/post-1"
        );
        assert!(json["createdAt"].is_string());

        let publication =
            build_standard_site_record(true, "at://did:plc:alice/site.standard.publication/main")
                .unwrap();
        let json = serde_json::to_value(publication).unwrap();
        assert_eq!(json["$type"], "site.standard.graph.subscription");
        assert_eq!(
            json["publication"],
            "at://did:plc:alice/site.standard.publication/main"
        );

        assert!(
            build_standard_site_record(false, "at://did:plc:alice/site.standard.publication/main")
                .is_err()
        );
        assert!(build_standard_site_record(true, "https://example.com/publication").is_err());
    }

    #[test]
    fn builds_follow_records_with_subject_did() {
        let record = build_follow_record("did:plc:bob").unwrap();
        let json = serde_json::to_value(record).unwrap();
        assert_eq!(json["$type"], "app.bsky.graph.follow");
        assert_eq!(json["subject"], "did:plc:bob");
        assert!(json["createdAt"].is_string());
        assert!(build_follow_record("bob.test").is_err());
    }

    #[test]
    fn only_deletes_own_records_from_expected_collection() {
        let did = Did::new("did:plc:alice".into()).unwrap();
        assert!(own_record_target(POST_URI, "app.bsky.feed.post", &did).is_ok());
        assert!(own_record_target(POST_URI, "app.bsky.feed.like", &did).is_err());

        let other = Did::new("did:plc:bob".into()).unwrap();
        assert!(own_record_target(POST_URI, "app.bsky.feed.post", &other).is_err());
    }
}
