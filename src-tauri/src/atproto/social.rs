use atrium_api::app::bsky::actor::defs::{ProfileView, ProfileViewDetailed};
use atrium_api::app::bsky::actor::{get_profile, search_actors};
use atrium_api::app::bsky::feed::defs::{ThreadViewPostParentRefs, ThreadViewPostRepliesItem};
use atrium_api::app::bsky::feed::{get_author_feed, get_post_thread, post, search_posts};
use atrium_api::app::bsky::graph::{get_followers, get_follows};
use atrium_api::app::bsky::notification::list_notifications;
use atrium_api::types::string::{AtIdentifier, Datetime};
use atrium_api::types::{LimitedU16, Object, TryFromUnknown, Union};
use serde::Serialize;

use crate::atproto::timeline::{
    PostAuthor, TimelinePage, TimelinePost, is_http_url, map_post_view, page_from_feed,
};
use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

/// One notification flattened for the frontend.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItem {
    pub id: String,
    pub reason: String,
    pub author: PostAuthor,
    pub text: String,
    pub indexed_at: String,
    pub is_read: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_subject: Option<String>,
}

/// One page of notifications.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPage {
    pub notifications: Vec<NotificationItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// Detailed profile header data.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub did: String,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// URI of the active account's follow record, when following.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_by: Option<bool>,
    /// URI of the active account's block record, when blocking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_post: Option<String>,
    pub followers: i64,
    pub follows: i64,
    pub posts: i64,
}

/// A compact actor row for search results.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorSummary {
    pub did: String,
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// One page of actor search results.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorSearchPage {
    pub actors: Vec<ActorSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// One page of an actor's follows or followers.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorListPage {
    pub actors: Vec<ActorSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// A reply and its nested replies in a thread.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadReply {
    pub post: TimelinePost,
    pub replies: Vec<ThreadReply>,
}

/// Focused post with its parent chain and replies.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadView {
    pub focus: TimelinePost,
    pub parents: Vec<TimelinePost>,
    pub replies: Vec<ThreadReply>,
}

pub(crate) fn parse_actor(actor: &str) -> Result<AtIdentifier, String> {
    let actor = actor.trim();
    if actor.is_empty() {
        return Err("actor is required".into());
    }
    actor
        .parse::<AtIdentifier>()
        .map_err(|_| "invalid actor identifier".into())
}

fn validate_at_uri(uri: &str) -> Result<(), String> {
    let rest = uri.strip_prefix("at://").ok_or("invalid AT URI")?;
    if rest.len() > 2048 || rest.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err("invalid AT URI".into());
    }
    if rest.split('/').count() != 3 || rest.split('/').any(str::is_empty) {
        return Err("invalid AT URI".into());
    }
    Ok(())
}

fn map_profile_author(profile: ProfileView) -> PostAuthor {
    let Object { data: profile, .. } = profile;
    PostAuthor {
        did: profile.did.as_ref().to_string(),
        display_name: profile.display_name,
        handle: profile.handle.as_ref().to_string(),
        avatar: profile.avatar.filter(|url| is_http_url(url)),
    }
}

pub(crate) fn map_actor_summary(profile: ProfileView) -> ActorSummary {
    let Object { data: profile, .. } = profile;
    ActorSummary {
        did: profile.did.as_ref().to_string(),
        handle: profile.handle.as_ref().to_string(),
        display_name: profile.display_name,
        avatar: profile.avatar.filter(|url| is_http_url(url)),
        description: profile.description,
    }
}

fn map_actor_list(profiles: Vec<ProfileView>, cursor: Option<String>) -> ActorListPage {
    ActorListPage {
        actors: profiles.into_iter().map(map_actor_summary).collect(),
        cursor,
    }
}

fn map_profile_summary(profile: ProfileViewDetailed) -> ProfileSummary {
    let Object { data: profile, .. } = profile;
    let (following, muted, blocked_by, blocking) = match profile.viewer {
        Some(viewer) => {
            let Object { data: viewer, .. } = viewer;
            (
                viewer.following,
                viewer.muted,
                viewer.blocked_by,
                viewer.blocking,
            )
        }
        None => (None, None, None, None),
    };
    ProfileSummary {
        did: profile.did.as_ref().to_string(),
        handle: profile.handle.as_ref().to_string(),
        display_name: profile.display_name,
        avatar: profile.avatar.filter(|url| is_http_url(url)),
        banner: profile.banner.filter(|url| is_http_url(url)),
        description: profile.description,
        following,
        muted,
        blocked_by,
        blocking,
        pronouns: profile.pronouns,
        created_at: profile.created_at.map(|date| date.as_str().to_string()),
        pinned_post: profile.pinned_post.map(|reference| reference.data.uri),
        followers: profile.followers_count.unwrap_or(0),
        follows: profile.follows_count.unwrap_or(0),
        posts: profile.posts_count.unwrap_or(0),
    }
}

fn map_notification(notification: list_notifications::Notification) -> NotificationItem {
    let Object {
        data: notification, ..
    } = notification;
    let text = post::RecordData::try_from_unknown(notification.record)
        .map_or_default(|record| record.text);
    NotificationItem {
        id: notification.uri,
        reason: notification.reason,
        author: map_profile_author(notification.author),
        text,
        indexed_at: notification.indexed_at.as_str().to_string(),
        is_read: notification.is_read,
        reason_subject: notification.reason_subject,
    }
}

/// Fetch one page of notifications for the active account.
///
/// # Errors
///
/// Returns [`AppError::Notifications`] when the request fails.
pub async fn fetch_notifications(
    agent: &ViewerAgent,
    cursor: Option<String>,
) -> Result<NotificationPage, AppError> {
    let params = list_notifications::ParametersData {
        cursor,
        limit: None,
        priority: None,
        reasons: None,
        seen_at: None,
    };
    let output = agent
        .get_notifications(params.into())
        .await
        .map_err(AppError::Notifications)?;
    Ok(NotificationPage {
        notifications: output
            .notifications
            .into_iter()
            .map(map_notification)
            .collect(),
        cursor: output.cursor,
    })
}

/// Fetch the current unread notification count.
///
/// # Errors
///
/// Returns [`AppError::Notifications`] when the request fails.
pub async fn fetch_unread_count(agent: &ViewerAgent) -> Result<i64, AppError> {
    agent
        .get_notification_unread_count()
        .await
        .map_err(AppError::Notifications)
}

/// Mark all notifications as seen.
///
/// # Errors
///
/// Returns [`AppError::Notifications`] when the request fails.
pub async fn mark_notifications_seen(agent: &ViewerAgent) -> Result<(), AppError> {
    let input = atrium_api::app::bsky::notification::update_seen::InputData {
        seen_at: Datetime::now(),
    };
    agent
        .update_notifications_seen(input.into())
        .await
        .map_err(AppError::Notifications)
}

/// Fetch the detailed profile for an actor.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when the actor cannot be resolved.
pub async fn fetch_profile(agent: &ViewerAgent, actor: &str) -> Result<ProfileSummary, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Profile)?;
    let params = get_profile::ParametersData { actor };
    let output = agent
        .get_profile(params.into())
        .await
        .map_err(AppError::Profile)?;
    Ok(map_profile_summary(output))
}

/// Fetch one page of an actor's posts.
///
/// # Errors
///
/// Returns [`AppError::Profile`] for an invalid actor, or
/// [`AppError::Timeline`] when the request fails.
pub async fn fetch_author_feed(
    agent: &ViewerAgent,
    actor: &str,
    cursor: Option<String>,
    filter: Option<&str>,
) -> Result<TimelinePage, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Profile)?;
    let params = get_author_feed::ParametersData {
        actor,
        cursor,
        filter: filter.map(str::to_string),
        include_pins: None,
        limit: None,
    };
    let output = agent
        .get_author_feed(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(page_from_feed(output.feed, output.cursor))
}

/// Search posts by query string.
///
/// # Errors
///
/// Returns [`AppError::Search`] when the request fails.
pub async fn search_posts(
    agent: &ViewerAgent,
    query: &str,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(TimelinePage {
            posts: Vec::new(),
            cursor: None,
        });
    }
    let params = search_posts::ParametersData {
        author: None,
        cursor,
        domain: None,
        lang: None,
        limit: None,
        mentions: None,
        q: query.to_string(),
        since: None,
        sort: None,
        tag: None,
        until: None,
        url: None,
    };
    let output = agent
        .search_posts(params.into())
        .await
        .map_err(AppError::Search)?;
    Ok(TimelinePage {
        posts: output.posts.into_iter().filter_map(map_post_view).collect(),
        cursor: output.cursor,
    })
}

/// Search actor profiles by query string.
///
/// # Errors
///
/// Returns [`AppError::Search`] when the request fails.
pub async fn search_actors(
    agent: &ViewerAgent,
    query: &str,
    cursor: Option<String>,
) -> Result<ActorSearchPage, AppError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(ActorSearchPage {
            actors: Vec::new(),
            cursor: None,
        });
    }
    let params = search_actors::ParametersData {
        q: Some(query.to_string()),
        term: None,
        cursor,
        limit: None,
    };
    let output = agent
        .search_actors(params.into())
        .await
        .map_err(AppError::Search)?;
    Ok(ActorSearchPage {
        actors: output.actors.into_iter().map(map_actor_summary).collect(),
        cursor: output.cursor,
    })
}

/// Fetch actors followed by an actor.
///
/// # Errors
///
/// Returns [`AppError::Follows`] when the actor is invalid or the request fails.
pub async fn fetch_follows(
    agent: &ViewerAgent,
    actor: &str,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Follows)?;
    let params = get_follows::ParametersData {
        actor,
        cursor,
        limit: None,
        sort: None,
    };
    let output = agent
        .get_follows(params.into())
        .await
        .map_err(AppError::Follows)?;
    Ok(map_actor_list(output.follows, output.cursor))
}

/// Fetch actors following an actor.
///
/// # Errors
///
/// Returns [`AppError::Follows`] when the actor is invalid or the request fails.
pub async fn fetch_followers(
    agent: &ViewerAgent,
    actor: &str,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Follows)?;
    let params = get_followers::ParametersData {
        actor,
        cursor,
        limit: None,
        sort: None,
    };
    let output = agent
        .get_followers(params.into())
        .await
        .map_err(AppError::Follows)?;
    Ok(map_actor_list(output.followers, output.cursor))
}

fn map_replies(
    replies: Option<Vec<Union<ThreadViewPostRepliesItem>>>,
    depth: u8,
) -> Vec<ThreadReply> {
    if depth == 0 {
        return Vec::new();
    }
    replies
        .unwrap_or_default()
        .into_iter()
        .filter_map(|child| {
            let Union::Refs(ThreadViewPostRepliesItem::ThreadViewPost(node)) = child else {
                return None;
            };
            let Object { data, .. } = *node;
            let post = map_post_view(data.post)?;
            let replies = map_replies(data.replies, depth - 1);
            Some(ThreadReply { post, replies })
        })
        .collect()
}

fn map_thread(thread: Union<get_post_thread::OutputThreadRefs>) -> Result<ThreadView, AppError> {
    let Union::Refs(get_post_thread::OutputThreadRefs::AppBskyFeedDefsThreadViewPost(node)) =
        thread
    else {
        return Err(AppError::Thread("post not found".into()));
    };
    let Object { data, .. } = *node;
    let focus =
        map_post_view(data.post).ok_or_else(|| AppError::Thread("invalid post record".into()))?;

    let mut parents = Vec::new();
    let mut parent = data.parent;
    while let Some(Union::Refs(refs)) = parent {
        match refs {
            ThreadViewPostParentRefs::ThreadViewPost(node) => {
                let Object { data, .. } = *node;
                if let Some(post) = map_post_view(data.post) {
                    parents.push(post);
                }
                parent = data.parent;
            }
            _ => break,
        }
    }
    parents.reverse();

    Ok(ThreadView {
        focus,
        parents,
        replies: map_replies(data.replies, 3),
    })
}

/// Fetch a post thread with its parents and replies.
///
/// # Errors
///
/// Returns [`AppError::Thread`] when the post cannot be found or parsed.
pub async fn fetch_thread(agent: &ViewerAgent, uri: &str) -> Result<ThreadView, AppError> {
    validate_at_uri(uri).map_err(AppError::Thread)?;
    let depth = LimitedU16::try_from(2u16).map_err(AppError::Thread)?;
    let parent_height = LimitedU16::try_from(10u16).map_err(AppError::Thread)?;
    let params = get_post_thread::ParametersData {
        depth: Some(depth),
        parent_height: Some(parent_height),
        uri: uri.to_string(),
    };
    let output = agent
        .get_post_thread(params.into())
        .await
        .map_err(AppError::Thread)?;
    map_thread(output.thread)
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_api::types::string::Did;

    #[test]
    fn maps_notification_post_text_and_author() {
        let notification: list_notifications::Notification =
            serde_json::from_value(serde_json::json!({
                "uri": "at://did:plc:alice/app.bsky.feed.like/1",
                "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
                "author": {
                    "did": "did:plc:alice",
                    "handle": "alice.test",
                    "displayName": "Alice",
                    "avatar": "https://cdn.example/avatar.png"
                },
                "reason": "reply",
                "reasonSubject": "at://did:plc:bob/app.bsky.feed.post/1",
                "record": {
                    "$type": "app.bsky.feed.post",
                    "createdAt": "2026-01-01T00:00:00.000Z",
                    "text": "Nice post"
                },
                "isRead": false,
                "indexedAt": "2026-01-01T00:00:02.000Z"
            }))
            .unwrap();

        let item = map_notification(notification);
        assert_eq!(item.id, "at://did:plc:alice/app.bsky.feed.like/1");
        assert_eq!(item.reason, "reply");
        assert_eq!(item.author.handle, "alice.test");
        assert_eq!(item.author.display_name.as_deref(), Some("Alice"));
        assert_eq!(item.text, "Nice post");
        assert!(!item.is_read);
        assert_eq!(
            item.reason_subject.as_deref(),
            Some("at://did:plc:bob/app.bsky.feed.post/1")
        );
    }

    #[test]
    fn filters_unsafe_profile_media_urls() {
        let profile: ProfileViewDetailed = serde_json::from_value(serde_json::json!({
            "did": "did:plc:alice",
            "handle": "alice.test",
            "avatar": "javascript:alert(1)",
            "banner": "https://cdn.example/banner.png",
            "followersCount": 12,
            "followsCount": 34,
            "postsCount": 56,
            "pronouns": "they/them",
            "createdAt": "2024-03-01T00:00:00.000Z",
            "viewer": {
                "following": "at://did:plc:bob/app.bsky.graph.follow/1",
                "muted": true,
                "blockedBy": true,
                "blocking": "at://did:plc:bob/app.bsky.graph.block/1"
            }
        }))
        .unwrap();
        let summary = map_profile_summary(profile);
        assert_eq!(summary.avatar, None);
        assert_eq!(
            summary.banner.as_deref(),
            Some("https://cdn.example/banner.png")
        );
        assert_eq!(summary.followers, 12);
        assert_eq!(summary.follows, 34);
        assert_eq!(summary.posts, 56);
        assert_eq!(summary.pronouns.as_deref(), Some("they/them"));
        assert_eq!(
            summary.created_at.as_deref(),
            Some("2024-03-01T00:00:00.000Z")
        );
        assert_eq!(
            summary.following.as_deref(),
            Some("at://did:plc:bob/app.bsky.graph.follow/1")
        );
        assert_eq!(summary.muted, Some(true));
        assert_eq!(summary.blocked_by, Some(true));
        assert_eq!(
            summary.blocking.as_deref(),
            Some("at://did:plc:bob/app.bsky.graph.block/1")
        );
    }

    #[test]
    fn parses_at_identifiers_and_rejects_blank_values() {
        assert!(parse_actor(" did:plc:alice ").is_ok());
        assert!(parse_actor("alice.test").is_ok());
        assert!(parse_actor("   ").is_err());
        assert!(parse_actor("not a valid handle").is_err());
    }

    #[test]
    fn maps_search_actor_summary() {
        let profile: ProfileView = serde_json::from_value(serde_json::json!({
            "did": "did:plc:alice",
            "handle": "alice.test",
            "displayName": "Alice",
            "avatar": "https://cdn.example/avatar.png",
            "description": "Hello"
        }))
        .unwrap();
        let actor = map_actor_summary(profile);
        assert_eq!(
            actor.did,
            Did::new("did:plc:alice".into()).unwrap().as_ref()
        );
        assert_eq!(actor.handle, "alice.test");
        assert_eq!(actor.description.as_deref(), Some("Hello"));
    }

    #[test]
    fn maps_follow_list_actors_and_filters_media() {
        let actor: ProfileView = serde_json::from_value(serde_json::json!({
            "did": "did:plc:bob",
            "handle": "bob.test",
            "displayName": "Bob",
            "avatar": "javascript:alert(1)",
            "description": "Hi"
        }))
        .unwrap();
        let page = map_actor_list(vec![actor], Some("next".into()));
        assert_eq!(page.actors.len(), 1);
        assert_eq!(page.actors[0].handle, "bob.test");
        assert_eq!(page.actors[0].avatar, None);
        assert_eq!(page.cursor.as_deref(), Some("next"));
    }

    fn post_view_json(uri: &str, text: &str) -> serde_json::Value {
        serde_json::json!({
            "uri": uri,
            "cid": "bafyreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku",
            "author": { "did": "did:plc:alice", "handle": "alice.test" },
            "record": {
                "$type": "app.bsky.feed.post",
                "createdAt": "2026-01-01T00:00:00.000Z",
                "text": text
            },
            "indexedAt": "2026-01-01T00:00:01.000Z"
        })
    }

    #[test]
    fn maps_thread_parents_focus_and_replies() {
        let thread: Union<get_post_thread::OutputThreadRefs> =
            serde_json::from_value(serde_json::json!({
                "$type": "app.bsky.feed.defs#threadViewPost",
                "post": post_view_json("at://did:plc:alice/app.bsky.feed.post/focus", "focus"),
                "parent": {
                    "$type": "app.bsky.feed.defs#threadViewPost",
                    "post": post_view_json("at://did:plc:alice/app.bsky.feed.post/parent", "parent"),
                    "parent": {
                        "$type": "app.bsky.feed.defs#threadViewPost",
                        "post": post_view_json("at://did:plc:alice/app.bsky.feed.post/root", "root")
                    }
                },
                "replies": [{
                    "$type": "app.bsky.feed.defs#threadViewPost",
                    "post": post_view_json("at://did:plc:alice/app.bsky.feed.post/r1", "reply"),
                    "replies": [{
                        "$type": "app.bsky.feed.defs#threadViewPost",
                        "post": post_view_json("at://did:plc:alice/app.bsky.feed.post/r2", "nested")
                    }]
                }]
            }))
            .unwrap();

        let view = map_thread(thread).unwrap();
        assert_eq!(view.focus.text, "focus");
        assert_eq!(
            view.parents
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>(),
            vec!["root", "parent"]
        );
        assert_eq!(view.replies.len(), 1);
        assert_eq!(view.replies[0].post.text, "reply");
        assert_eq!(view.replies[0].replies[0].post.text, "nested");
    }
}
