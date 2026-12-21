use atrium_api::app::bsky::actor::defs::{
    ProfileView, ProfileViewDetailed, StatusView, VerificationState,
};
use atrium_api::app::bsky::actor::{get_profile, search_actors};
use atrium_api::app::bsky::feed::defs::{ThreadViewPostParentRefs, ThreadViewPostRepliesItem};
use atrium_api::app::bsky::feed::{
    get_actor_feeds, get_author_feed, get_likes, get_post_thread, get_quotes, get_reposted_by,
    post, search_posts,
};
use atrium_api::app::bsky::graph::{
    get_followers, get_follows, get_lists, mute_thread, unmute_thread,
};
use atrium_api::app::bsky::notification::{
    list_activity_subscriptions, list_notifications, put_activity_subscription,
};
use atrium_api::app::bsky::unspecced::get_atmosphere_apps;
use atrium_api::com::atproto::admin::defs::RepoRefData;
use atrium_api::com::atproto::moderation::create_report;
use atrium_api::com::atproto::repo::strong_ref::MainData as StrongRefData;
use atrium_api::types::string::{AtIdentifier, Cid, Datetime, Did};
use atrium_api::types::{LimitedU16, Object, TryFromUnknown, Union};
use serde::{Deserialize, Serialize};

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
    pub links: Vec<ProfileLinkSummary>,
    #[serde(default)]
    pub verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_followers: Option<KnownFollowersSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_subscription: Option<ActivitySubscriptionSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_activity_subscriptions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_status: Option<LiveStatusSummary>,
    pub followers: i64,
    pub follows: i64,
    pub posts: i64,
}

/// Active live status advertised on a profile.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStatusSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// One curated Atmosphere app shown in the directory view.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AtmosphereApp {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<String>,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_did: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_handle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_avatar: Option<String>,
}

/// Followers of a profile that the active account also follows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownFollowersSummary {
    pub count: i64,
    pub followers: Vec<ActorSummary>,
}

/// Activity notifications requested for a profile by the active account.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySubscriptionSummary {
    pub post: bool,
    pub reply: bool,
}

/// One profile link resolved by the appview.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileLinkSummary {
    pub uri: String,
    pub cid: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// A feed generator created or saved by an actor.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorFeedSummary {
    pub uri: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_handle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<usize>,
}

/// A curation list owned by an actor.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorListSummary {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    pub purpose: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<usize>,
}

/// Report target supplied by the moderation dialog.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportInput {
    /// `post` or `actor`.
    pub subject_type: String,
    #[serde(default)]
    pub uri: Option<String>,
    #[serde(default)]
    pub cid: Option<String>,
    #[serde(default)]
    pub did: Option<String>,
    pub reason_type: String,
    #[serde(default)]
    pub reason: Option<String>,
}

/// A compact actor row for search results.
#[derive(Debug, Clone, Serialize)]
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
    #[serde(default)]
    pub verified: bool,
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

fn is_verified(verification: Option<VerificationState>) -> bool {
    verification.is_some_and(|verification| {
        let Object { data, .. } = verification;
        data.verified_status == "valid"
    })
}

fn map_profile_author(profile: ProfileView) -> PostAuthor {
    let Object { data: profile, .. } = profile;
    let verified = is_verified(profile.verification);
    PostAuthor {
        did: profile.did.as_ref().to_string(),
        display_name: profile.display_name,
        handle: profile.handle.as_ref().to_string(),
        avatar: profile.avatar.filter(|url| is_http_url(url)),
        verified,
    }
}

pub(crate) fn map_actor_summary(profile: ProfileView) -> ActorSummary {
    let Object { data: profile, .. } = profile;
    let verified = is_verified(profile.verification);
    ActorSummary {
        did: profile.did.as_ref().to_string(),
        handle: profile.handle.as_ref().to_string(),
        display_name: profile.display_name,
        avatar: profile.avatar.filter(|url| is_http_url(url)),
        description: profile.description,
        verified,
    }
}

fn map_basic_actor_summary(
    profile: atrium_api::app::bsky::actor::defs::ProfileViewBasic,
) -> ActorSummary {
    let Object { data: profile, .. } = profile;
    let verified = is_verified(profile.verification);
    ActorSummary {
        did: profile.did.as_ref().to_string(),
        handle: profile.handle.as_ref().to_string(),
        display_name: profile.display_name,
        avatar: profile.avatar.filter(|url| is_http_url(url)),
        description: None,
        verified,
    }
}

fn map_actor_list(profiles: Vec<ProfileView>, cursor: Option<String>) -> ActorListPage {
    ActorListPage {
        actors: profiles.into_iter().map(map_actor_summary).collect(),
        cursor,
    }
}

fn map_live_status(status: Option<StatusView>) -> Option<LiveStatusSummary> {
    let status = status?;
    let Object { data, .. } = status;
    if data.status != "app.bsky.actor.status#live"
        || data.is_disabled == Some(true)
        || data.is_active == Some(false)
    {
        return None;
    }
    let record = serde_json::to_value(&data.record).ok();
    let external = record
        .as_ref()
        .and_then(|value| value.get("embed"))
        .and_then(|embed| embed.get("external"));
    let title = external
        .and_then(|value| value.get("title"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let url = external
        .and_then(|value| value.get("uri"))
        .and_then(serde_json::Value::as_str)
        .filter(|value| is_http_url(value))
        .map(str::to_string);
    Some(LiveStatusSummary {
        uri: data.uri.filter(|value| value.starts_with("at://")),
        title,
        url,
        expires_at: data.expires_at.map(|date| date.as_str().to_string()),
    })
}

fn map_atmosphere_app(card: get_atmosphere_apps::AppCard) -> Option<AtmosphereApp> {
    let Object { data, .. } = card;
    let id = data.id?.trim().to_string();
    let title = data.title?.trim().to_string();
    let raw_url = data.url?.trim().to_string();
    if !is_http_url(&raw_url) && !raw_url.starts_with("at://") {
        return None;
    }
    let url = raw_url;
    if id.is_empty() || title.is_empty() {
        return None;
    }
    let profile = data.profile.map(|profile| {
        let Object { data, .. } = profile;
        data
    });
    Some(AtmosphereApp {
        id,
        title,
        description: data
            .description
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
        logo: data.logo.filter(|url| is_http_url(url)),
        banner: data.banner.filter(|url| is_http_url(url)),
        url,
        category: data
            .category
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),

        profile_did: profile
            .as_ref()
            .map(|profile| profile.did.as_ref().to_string()),
        profile_handle: profile
            .as_ref()
            .map(|profile| profile.handle.as_ref().to_string()),
        profile_name: profile
            .as_ref()
            .and_then(|profile| profile.display_name.clone()),
        profile_avatar: profile
            .as_ref()
            .and_then(|profile| profile.avatar.clone())
            .filter(|url| is_http_url(url)),
    })
}

/// Fetch curated Atmosphere apps for the directory view.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_atmosphere_apps(
    agent: &ViewerAgent,
    category: Option<String>,
) -> Result<Vec<AtmosphereApp>, AppError> {
    let category = category
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let params = get_atmosphere_apps::ParametersData { category };
    let output = match agent.get_atmosphere_apps(params.clone().into()).await {
        Ok(output) => output,
        Err(error) if error.contains("OAuth credentials are not supported") => agent
            .get_atmosphere_apps_direct(params.into())
            .await
            .map_err(AppError::Timeline)?,
        Err(error) => return Err(AppError::Timeline(error)),
    };
    Ok(output
        .apps
        .into_iter()
        .filter_map(map_atmosphere_app)
        .collect())
}

fn map_profile_summary(profile: ProfileViewDetailed) -> ProfileSummary {
    let Object { data: profile, .. } = profile;
    let (
        following,
        muted,
        blocked_by,
        blocking,
        known_followers,
        followed_by,
        activity_subscription,
    ) = match profile.viewer {
        Some(viewer) => {
            let Object { data: viewer, .. } = viewer;
            let known_followers = viewer.known_followers.map(|known| {
                let Object { data, .. } = known;
                KnownFollowersSummary {
                    count: data.count,
                    followers: data
                        .followers
                        .into_iter()
                        .map(map_basic_actor_summary)
                        .collect(),
                }
            });
            let activity_subscription = viewer.activity_subscription.map(|sub| {
                let Object { data, .. } = sub;
                ActivitySubscriptionSummary {
                    post: data.post,
                    reply: data.reply,
                }
            });
            (
                viewer.following,
                viewer.muted,
                viewer.blocked_by,
                viewer.blocking,
                known_followers,
                viewer.followed_by,
                activity_subscription,
            )
        }
        None => (None, None, None, None, None, None, None),
    };
    let allow_activity_subscriptions = profile.associated.and_then(|associated| {
        let Object { data, .. } = associated;
        data.activity_subscription.map(|subscription| {
            let Object { data, .. } = subscription;
            data.allow_subscriptions
        })
    });
    let verified = is_verified(profile.verification);
    let live_status = map_live_status(profile.status);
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
        links: profile
            .links
            .unwrap_or_default()
            .into_iter()
            .filter_map(|link| {
                let Object { data, .. } = link;
                let url = data.url.trim().to_string();
                if !(url.starts_with("https://") || url.starts_with("http://")) {
                    return None;
                }
                let cid = serde_json::to_value(&data.cid)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_string))?;
                Some(ProfileLinkSummary {
                    uri: data.uri,
                    cid,
                    url,
                    title: data
                        .title
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty()),
                    icon: data.icon.filter(|url| is_http_url(url)),
                })
            })
            .collect(),
        verified,
        known_followers,
        followed_by,
        activity_subscription,
        allow_activity_subscriptions,
        live_status,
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
    priority: bool,
) -> Result<NotificationPage, AppError> {
    let params = list_notifications::ParametersData {
        cursor,
        limit: None,
        priority: Some(priority),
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

/// Optional filters for post search.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPostsFilters {
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub mentions: Option<String>,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
}

fn clean_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn validate_date_filter(value: Option<&str>, name: &str) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let valid = value.len() <= 32
        && !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_digit()
                || c == '-'
                || c == 'T'
                || c == ':'
                || c == 'Z'
                || c == '.'
                || c == '+'
        });
    if valid {
        Ok(Some(value.to_string()))
    } else {
        Err(format!("invalid {name} filter"))
    }
}

fn validate_lang_filter(
    value: Option<&str>,
) -> Result<Option<atrium_api::types::string::Language>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    value
        .parse::<atrium_api::types::string::Language>()
        .map(Some)
        .map_err(|_| "invalid language filter".to_string())
}

fn parse_optional_identifier(
    value: Option<&str>,
    name: &str,
) -> Result<Option<AtIdentifier>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    value
        .parse::<AtIdentifier>()
        .map(Some)
        .map_err(|_| format!("invalid {name} filter"))
}

/// Search posts by query string and optional filters.
///
/// # Errors
///
/// Returns [`AppError::Search`] when a filter is invalid or the request fails.
pub async fn search_posts(
    agent: &ViewerAgent,
    query: &str,
    cursor: Option<String>,
    filters: SearchPostsFilters,
) -> Result<TimelinePage, AppError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(TimelinePage {
            posts: Vec::new(),
            cursor: None,
        });
    }
    let since = clean_filter(filters.since.as_deref());
    let until = clean_filter(filters.until.as_deref());
    let lang = clean_filter(filters.lang.as_deref());
    let author = clean_filter(filters.author.as_deref());
    let mentions = clean_filter(filters.mentions.as_deref());
    let domain = clean_filter(filters.domain.as_deref());
    let sort = clean_filter(filters.sort.as_deref());
    if let Some(value) = sort.as_deref()
        && value != "top"
        && value != "latest"
    {
        return Err(AppError::Search("invalid sort filter".into()));
    }
    if let Some(value) = domain.as_deref()
        && (value.len() > 253 || value.chars().any(|c| c.is_whitespace() || c.is_control()))
    {
        return Err(AppError::Search("invalid domain filter".into()));
    }
    let params = search_posts::ParametersData {
        author: parse_optional_identifier(author.as_deref(), "author").map_err(AppError::Search)?,
        cursor,
        domain,
        lang: validate_lang_filter(lang.as_deref()).map_err(AppError::Search)?,
        limit: None,
        mentions: parse_optional_identifier(mentions.as_deref(), "mentions")
            .map_err(AppError::Search)?,
        q: query.to_string(),
        since: validate_date_filter(since.as_deref(), "since").map_err(AppError::Search)?,
        sort,
        tag: None,
        until: validate_date_filter(until.as_deref(), "until").map_err(AppError::Search)?,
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

/// Fetch followers of an actor that the active account also follows.
///
/// # Errors
///
/// Returns [`AppError::Follows`] when the actor is invalid or the request fails.
pub async fn fetch_known_followers(
    agent: &ViewerAgent,
    actor: &str,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Follows)?;
    let params = atrium_api::app::bsky::graph::get_known_followers::ParametersData {
        actor,
        cursor,
        limit: None,
    };
    let output = agent
        .get_known_followers(params.into())
        .await
        .map_err(AppError::Follows)?;
    Ok(map_actor_list(output.followers, output.cursor))
}

/// Ask the appview to notify the active account about an actor's activity.
///
/// # Errors
///
/// Returns [`AppError::Profile`] when the DID is invalid, or
/// [`AppError::Settings`] when the request fails.
pub async fn set_activity_subscription(
    agent: &ViewerAgent,
    actor: &str,
    post: bool,
    reply: bool,
) -> Result<ActivitySubscriptionSummary, AppError> {
    let subject = actor
        .trim()
        .parse::<Did>()
        .map_err(|_| AppError::Profile("invalid actor DID".into()))?;
    let input = put_activity_subscription::InputData {
        activity_subscription:
            atrium_api::app::bsky::notification::defs::ActivitySubscriptionData { post, reply }
                .into(),
        subject,
    };
    let output = agent
        .put_activity_subscription(input.into())
        .await
        .map_err(AppError::Settings)?;
    let subscription = output
        .activity_subscription
        .map(|sub| {
            let Object { data, .. } = sub;
            ActivitySubscriptionSummary {
                post: data.post,
                reply: data.reply,
            }
        })
        .unwrap_or(ActivitySubscriptionSummary { post, reply });
    Ok(subscription)
}

/// List accounts the active account receives activity notifications for.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_activity_subscriptions(
    agent: &ViewerAgent,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    let params = list_activity_subscriptions::ParametersData {
        cursor,
        limit: None,
    };
    let output = agent
        .list_activity_subscriptions(params.into())
        .await
        .map_err(AppError::Settings)?;
    Ok(map_actor_list(output.subscriptions, output.cursor))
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

fn validate_post_uri(uri: &str) -> Result<(), String> {
    validate_at_uri(uri)?;
    let collection = uri
        .strip_prefix("at://")
        .and_then(|rest| rest.split('/').nth(1))
        .unwrap_or_default();
    if collection == "app.bsky.feed.post" {
        Ok(())
    } else {
        Err("invalid post URI".into())
    }
}

/// Mute or unmute notifications for a thread rooted at the given post.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the URI is invalid or the request fails.
pub async fn set_thread_muted(
    agent: &ViewerAgent,
    root: &str,
    muted: bool,
) -> Result<(), AppError> {
    let root = root.trim().to_string();
    validate_post_uri(&root).map_err(AppError::Moderation)?;
    if muted {
        agent
            .mute_thread(mute_thread::InputData { root }.into())
            .await
    } else {
        agent
            .unmute_thread(unmute_thread::InputData { root }.into())
            .await
    }
    .map_err(AppError::Moderation)
}

const REPORT_REASON_TYPES: [(&str, &str); 6] = [
    ("spam", "com.atproto.moderation.defs#reasonSpam"),
    ("violation", "com.atproto.moderation.defs#reasonViolation"),
    ("sexual", "com.atproto.moderation.defs#reasonSexual"),
    ("rude", "com.atproto.moderation.defs#reasonRude"),
    ("misleading", "com.atproto.moderation.defs#reasonMisleading"),
    ("other", "com.atproto.moderation.defs#reasonOther"),
];

fn report_reason_type(value: &str) -> Option<&'static str> {
    REPORT_REASON_TYPES
        .iter()
        .find_map(|(short, full)| (*short == value).then_some(*full))
}

/// File a moderation report against a post or an account.
///
/// # Errors
///
/// Returns [`AppError::Moderation`] when the input is invalid or the request fails.
pub async fn create_content_report(
    agent: &ViewerAgent,
    input: &ReportInput,
) -> Result<i64, AppError> {
    let reason_type = report_reason_type(input.reason_type.trim())
        .ok_or_else(|| AppError::Moderation("invalid report reason".into()))?;
    let subject = match input.subject_type.trim() {
        "post" => {
            let uri = input
                .uri
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| AppError::Moderation("report post URI is required".into()))?;
            validate_post_uri(uri).map_err(AppError::Moderation)?;
            let cid_text = input
                .cid
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| AppError::Moderation("report post CID is required".into()))?;
            let cid: Cid = cid_text
                .parse()
                .map_err(|_| AppError::Moderation("invalid report post CID".into()))?;
            let reference = StrongRefData {
                cid,
                uri: uri.to_string(),
            };
            Union::Refs(
                create_report::InputSubjectRefs::ComAtprotoRepoStrongRefMain(Box::new(
                    reference.into(),
                )),
            )
        }
        "actor" => {
            let did_text = input
                .did
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| AppError::Moderation("report account DID is required".into()))?;
            let did: Did = did_text
                .parse()
                .map_err(|_| AppError::Moderation("invalid report account DID".into()))?;
            Union::Refs(create_report::InputSubjectRefs::ComAtprotoAdminDefsRepoRef(
                Box::new(RepoRefData { did }.into()),
            ))
        }
        _ => return Err(AppError::Moderation("invalid report subject".into())),
    };
    let reason = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.chars().take(1000).collect::<String>());
    let data = create_report::InputData {
        mod_tool: None,
        reason,
        reason_type: reason_type.to_string(),
        subject,
    };
    let output = agent
        .create_report(data.into())
        .await
        .map_err(AppError::Moderation)?;
    Ok(output.id)
}

/// Fetch actors who liked a post.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_post_likes(
    agent: &ViewerAgent,
    uri: &str,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    validate_post_uri(uri).map_err(AppError::Timeline)?;
    let params = get_likes::ParametersData {
        cid: None,
        cursor,
        limit: None,
        uri: uri.to_string(),
    };
    let output = agent
        .get_likes(params.into())
        .await
        .map_err(AppError::Timeline)?;
    let actors = output
        .likes
        .into_iter()
        .map(|like| {
            let Object { data, .. } = like;
            map_actor_summary(data.actor)
        })
        .collect();
    Ok(ActorListPage {
        actors,
        cursor: output.cursor,
    })
}

/// Fetch actors who reposted a post.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_post_reposts(
    agent: &ViewerAgent,
    uri: &str,
    cursor: Option<String>,
) -> Result<ActorListPage, AppError> {
    validate_post_uri(uri).map_err(AppError::Timeline)?;
    let params = get_reposted_by::ParametersData {
        cid: None,
        cursor,
        limit: None,
        uri: uri.to_string(),
    };
    let output = agent
        .get_reposted_by(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(ActorListPage {
        actors: output
            .reposted_by
            .into_iter()
            .map(map_actor_summary)
            .collect(),
        cursor: output.cursor,
    })
}

/// Fetch posts that quote a post.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_post_quotes(
    agent: &ViewerAgent,
    uri: &str,
    cursor: Option<String>,
) -> Result<TimelinePage, AppError> {
    validate_post_uri(uri).map_err(AppError::Timeline)?;
    let params = get_quotes::ParametersData {
        cid: None,
        cursor,
        limit: None,
        sort: None,
        uri: uri.to_string(),
    };
    let output = agent
        .get_quotes(params.into())
        .await
        .map_err(AppError::Timeline)?;
    Ok(TimelinePage {
        posts: output.posts.into_iter().filter_map(map_post_view).collect(),
        cursor: output.cursor,
    })
}

/// Fetch feed generators created by an actor.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_actor_feeds(
    agent: &ViewerAgent,
    actor: &str,
) -> Result<Vec<ActorFeedSummary>, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Profile)?;
    let output = agent
        .get_actor_feeds(
            get_actor_feeds::ParametersData {
                actor,
                cursor: None,
                limit: None,
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .feeds
        .into_iter()
        .map(|feed| {
            let Object { data, .. } = feed;
            ActorFeedSummary {
                uri: data.uri,
                title: data.display_name.trim().to_string(),
                description: data
                    .description
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty()),
                avatar: data.avatar.filter(|url| is_http_url(url)),
                creator_handle: Some(data.creator.data.handle.as_str().to_string()),
                like_count: data.like_count,
            }
        })
        .collect())
}

/// Fetch lists owned by an actor.
///
/// # Errors
///
/// Returns [`AppError::Timeline`] when the request fails.
pub async fn fetch_actor_lists(
    agent: &ViewerAgent,
    actor: &str,
) -> Result<Vec<ActorListSummary>, AppError> {
    let actor = parse_actor(actor).map_err(AppError::Profile)?;
    let output = agent
        .get_lists(
            get_lists::ParametersData {
                actor,
                cursor: None,
                limit: None,
                purposes: None,
            }
            .into(),
        )
        .await
        .map_err(AppError::Timeline)?;
    Ok(output
        .lists
        .into_iter()
        .map(|list| {
            let Object { data, .. } = list;
            ActorListSummary {
                uri: data.uri,
                name: data.name,
                description: data
                    .description
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty()),
                avatar: data.avatar.filter(|url| is_http_url(url)),
                purpose: data.purpose,
                list_item_count: data.list_item_count,
            }
        })
        .collect())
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
            "associated": {
                "activitySubscription": { "allowSubscriptions": "followers" }
            },
            "verification": {
                "verifiedStatus": "valid",
                "trustedVerifierStatus": "none",
                "verifications": []
            },
            "viewer": {
                "following": "at://did:plc:bob/app.bsky.graph.follow/1",
                "followedBy": "at://did:plc:bob/app.bsky.graph.follow/2",
                "muted": true,
                "blockedBy": true,
                "blocking": "at://did:plc:bob/app.bsky.graph.block/1",
                "activitySubscription": { "post": true, "reply": false },
                "knownFollowers": {
                    "count": 2,
                    "followers": [{
                        "did": "did:plc:carol",
                        "handle": "carol.test",
                        "displayName": "Carol",
                        "verification": {
                            "verifiedStatus": "valid",
                            "trustedVerifierStatus": "none",
                            "verifications": []
                        }
                    }]
                }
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
        assert!(summary.verified);
        assert_eq!(
            summary.followed_by.as_deref(),
            Some("at://did:plc:bob/app.bsky.graph.follow/2")
        );
        assert_eq!(
            summary.allow_activity_subscriptions.as_deref(),
            Some("followers")
        );
        let subscription = summary
            .activity_subscription
            .expect("activity subscription");
        assert!(subscription.post);
        assert!(!subscription.reply);
        let known = summary.known_followers.expect("known followers");
        assert_eq!(known.count, 2);
        assert_eq!(known.followers.len(), 1);
        assert_eq!(known.followers[0].handle, "carol.test");
        assert!(known.followers[0].verified);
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

    #[test]
    fn maps_report_reason_types_to_namespaced_lexicon_values() {
        assert_eq!(
            report_reason_type("spam"),
            Some("com.atproto.moderation.defs#reasonSpam")
        );
        assert_eq!(
            report_reason_type("violation"),
            Some("com.atproto.moderation.defs#reasonViolation")
        );
        assert_eq!(
            report_reason_type("sexual"),
            Some("com.atproto.moderation.defs#reasonSexual")
        );
        assert_eq!(
            report_reason_type("rude"),
            Some("com.atproto.moderation.defs#reasonRude")
        );
        assert_eq!(
            report_reason_type("misleading"),
            Some("com.atproto.moderation.defs#reasonMisleading")
        );
        assert_eq!(
            report_reason_type("other"),
            Some("com.atproto.moderation.defs#reasonOther")
        );
        assert_eq!(report_reason_type("unknown"), None);
    }
}
