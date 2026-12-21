use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;

use crate::atproto::timeline::is_http_url;
use atrium_api::app::bsky::actor::defs::{
    AdultContentPrefData, ContentLabelPrefData, FeedViewPrefData, HiddenPostsPrefData,
    InterestsPrefData, LabelerPrefItemData, LabelersPrefData, MutedWordData, MutedWordsPrefData,
    PostInteractionSettingsPrefData, PostInteractionSettingsPrefThreadgateAllowRulesItem,
    PreferencesItem, ThreadViewPrefData, VerificationPrefsData,
};
use atrium_api::app::bsky::actor::get_preferences;
use atrium_api::app::bsky::feed::threadgate::{FollowingRuleData, MentionRuleData};
use atrium_api::app::bsky::notification::defs::{
    FilterablePreference, FilterablePreferenceData, Preference as BasicNotificationPreference,
    PreferenceData as BasicNotificationPreferenceData, Preferences as NotificationPreferences,
};
use atrium_api::app::bsky::notification::put_preferences_v2;
use atrium_api::chat::bsky::actor::declaration::RecordData as ChatDeclarationData;
use atrium_api::chat::bsky::notification::defs::{
    ChatPreference, ChatPreferenceData, Preferences as ChatNotificationPreferences,
};
use atrium_api::chat::bsky::notification::put_preferences as chat_notification_put_preferences;
use atrium_api::com::atproto::repo::{get_record, put_record};
use atrium_api::com::atproto::server::{create_app_password, update_email};
use atrium_api::types::string::{AtIdentifier, Datetime, Did, Nsid, RecordKey};
use atrium_api::types::{Object, TryFromUnknown, TryIntoUnknown, Union};
use serde::{Deserialize, Serialize};

use crate::atproto::viewer::ViewerAgent;
use crate::error::AppError;

const CHAT_DECLARATION_COLLECTION: &str = "chat.bsky.actor.declaration";
const CHAT_DECLARATION_RKEY: &str = "self";
const HOME_FEED_KEY: &str = "home";
const DEFAULT_THREAD_SORT: &str = "hotness";
const ALLOW_VALUES: [&str; 3] = ["all", "following", "none"];
const LABEL_VISIBILITIES: [&str; 3] = ["show", "warn", "hide"];
const THREAD_SORTS: [&str; 5] = ["hotness", "oldest", "newest", "most-likes", "random"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatSettings {
    pub allow_incoming: String,
    pub allow_group_invites: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatNotificationPref {
    pub include: String,
    pub push: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatNotificationPrefs {
    pub chat: ChatNotificationPref,
    pub chat_request: ChatNotificationPref,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatNotificationPrefInput {
    pub name: String,
    pub include: String,
    pub push: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterableNotificationPref {
    pub include: String,
    pub list: bool,
    pub push: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BasicNotificationPref {
    pub list: bool,
    pub push: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppNotificationPrefs {
    pub follow: FilterableNotificationPref,
    pub like: FilterableNotificationPref,
    pub like_via_repost: FilterableNotificationPref,
    pub mention: FilterableNotificationPref,
    pub quote: FilterableNotificationPref,
    pub reply: FilterableNotificationPref,
    pub repost: FilterableNotificationPref,
    pub repost_via_repost: FilterableNotificationPref,
    pub starterpack_joined: BasicNotificationPref,
    pub subscribed_post: BasicNotificationPref,
    pub unverified: BasicNotificationPref,
    pub verified: BasicNotificationPref,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPrefInput {
    pub name: String,
    #[serde(default)]
    pub include: String,
    pub list: bool,
    pub push: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MutedWordItem {
    pub id: String,
    pub value: String,
    pub targets: Vec<String>,
    pub actor_target: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "FeedViewSettings mirrors the AT Protocol feed view flags"
)]
pub struct FeedViewSettings {
    pub hide_replies: bool,
    pub hide_replies_by_unfollowed: bool,
    pub hide_reposts: bool,
    pub hide_quote_posts: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreadViewSettings {
    pub sort: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplaySettings {
    pub feed_view: FeedViewSettings,
    pub thread_view: ThreadViewSettings,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentLabelVisibility {
    pub label: String,
    pub visibility: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentSettings {
    pub adult_content_enabled: bool,
    pub labels: Vec<ContentLabelVisibility>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelerSummary {
    pub did: String,
    pub handle: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPasswordSummary {
    pub name: String,
    pub created_at: String,
    pub privileged: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedAppPassword {
    pub name: String,
    pub password: String,
    pub created_at: String,
    pub privileged: bool,
}

fn validate_choice<'a>(value: &'a str, allowed: &[&str], name: &str) -> Result<&'a str, AppError> {
    let value = value.trim();
    if allowed.contains(&value) {
        Ok(value)
    } else {
        Err(AppError::Settings(format!("invalid {name}: {value}")))
    }
}

fn validate_muted_word(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 100 {
        Err(AppError::Settings("invalid muted word".into()))
    } else {
        Ok(value.to_string())
    }
}

fn generate_muted_word_id() -> String {
    let micros = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or_default(|duration| duration.as_micros());
    format!("mw{micros:x}")
}

fn notification_pref(pref: &Object<FilterablePreferenceData>) -> FilterableNotificationPref {
    FilterableNotificationPref {
        include: pref.data.include.clone(),
        list: pref.data.list,
        push: pref.data.push,
    }
}

fn basic_notification_pref(
    pref: &Object<BasicNotificationPreferenceData>,
) -> BasicNotificationPref {
    BasicNotificationPref {
        list: pref.data.list,
        push: pref.data.push,
    }
}

fn map_notification_prefs(prefs: &NotificationPreferences) -> AppNotificationPrefs {
    let data = &prefs.data;
    AppNotificationPrefs {
        follow: notification_pref(&data.follow),
        like: notification_pref(&data.like),
        like_via_repost: notification_pref(&data.like_via_repost),
        mention: notification_pref(&data.mention),
        quote: notification_pref(&data.quote),
        reply: notification_pref(&data.reply),
        repost: notification_pref(&data.repost),
        repost_via_repost: notification_pref(&data.repost_via_repost),
        starterpack_joined: basic_notification_pref(&data.starterpack_joined),
        subscribed_post: basic_notification_pref(&data.subscribed_post),
        unverified: basic_notification_pref(&data.unverified),
        verified: basic_notification_pref(&data.verified),
    }
}

/// Fetch the account's notification type preferences.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_notification_prefs(
    agent: &ViewerAgent,
) -> Result<AppNotificationPrefs, AppError> {
    let output = agent
        .get_notification_preferences()
        .await
        .map_err(AppError::Settings)?;
    Ok(map_notification_prefs(&output.preferences))
}

/// Update one notification type preference and return all of them.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the input is invalid or the request fails.
pub async fn update_notification_pref(
    agent: &ViewerAgent,
    input: NotificationPrefInput,
) -> Result<AppNotificationPrefs, AppError> {
    let name = input.name.trim();
    let mut data = put_preferences_v2::InputData {
        chat: None,
        follow: None,
        like: None,
        like_via_repost: None,
        mention: None,
        quote: None,
        reply: None,
        repost: None,
        repost_via_repost: None,
        starterpack_joined: None,
        subscribed_post: None,
        unverified: None,
        verified: None,
    };
    let filterable = matches!(
        name,
        "follow"
            | "like"
            | "like_via_repost"
            | "mention"
            | "quote"
            | "reply"
            | "repost"
            | "repost_via_repost"
    );
    let basic = matches!(
        name,
        "starterpack_joined" | "subscribed_post" | "unverified" | "verified"
    );
    if filterable {
        let include = validate_choice(&input.include, &["all", "follows"], "notification filter")?;
        let pref: FilterablePreference = FilterablePreferenceData {
            include: include.to_string(),
            list: input.list,
            push: input.push,
        }
        .into();
        match name {
            "follow" => data.follow = Some(pref),
            "like" => data.like = Some(pref),
            "like_via_repost" => data.like_via_repost = Some(pref),
            "mention" => data.mention = Some(pref),
            "quote" => data.quote = Some(pref),
            "reply" => data.reply = Some(pref),
            "repost" => data.repost = Some(pref),
            "repost_via_repost" => data.repost_via_repost = Some(pref),
            _ => {}
        }
    } else if basic {
        let pref: BasicNotificationPreference = BasicNotificationPreferenceData {
            list: input.list,
            push: input.push,
        }
        .into();
        match name {
            "starterpack_joined" => data.starterpack_joined = Some(pref),
            "subscribed_post" => data.subscribed_post = Some(pref),
            "unverified" => data.unverified = Some(pref),
            "verified" => data.verified = Some(pref),
            _ => {}
        }
    } else {
        return Err(AppError::Settings(format!(
            "invalid notification type: {name}"
        )));
    }
    let output = agent
        .put_notification_preferences(data.into())
        .await
        .map_err(AppError::Settings)?;
    Ok(map_notification_prefs(&output.preferences))
}

fn declaration_targets(did: &Did) -> Result<(AtIdentifier, Nsid, RecordKey), AppError> {
    let collection = Nsid::new(CHAT_DECLARATION_COLLECTION.into())
        .map_err(|error| AppError::Settings(error.to_string()))?;
    let rkey = CHAT_DECLARATION_RKEY
        .parse::<RecordKey>()
        .map_err(|error| AppError::Settings(error.to_string()))?;
    let repo: AtIdentifier = did.clone().into();
    Ok((repo, collection, rkey))
}

fn default_chat_settings() -> ChatSettings {
    ChatSettings {
        allow_incoming: "following".to_string(),
        allow_group_invites: "following".to_string(),
    }
}

/// Fetch who can message and invite the active account.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_chat_settings(agent: &ViewerAgent) -> Result<ChatSettings, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, rkey) = declaration_targets(&did)?;
    let params = get_record::ParametersData {
        cid: None,
        collection,
        repo,
        rkey,
    };
    match agent.get_record_optional(params.into()).await {
        Ok(Some(output)) => {
            let data = ChatDeclarationData::try_from_unknown(output.value)
                .map_err(|error| AppError::Settings(error.to_string()))?;
            Ok(ChatSettings {
                allow_incoming: data.allow_incoming,
                allow_group_invites: data
                    .allow_group_invites
                    .unwrap_or_else(|| "following".to_string()),
            })
        }
        Ok(None) => Ok(default_chat_settings()),
        Err(error) => Err(AppError::Settings(error)),
    }
}

/// Update who can message and invite the active account.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the input is invalid or the request fails.
pub async fn update_chat_settings(
    agent: &ViewerAgent,
    allow_incoming: &str,
    allow_group_invites: &str,
) -> Result<ChatSettings, AppError> {
    let allow_incoming = validate_choice(allow_incoming, &ALLOW_VALUES, "allowIncoming")?;
    let allow_group_invites =
        validate_choice(allow_group_invites, &ALLOW_VALUES, "allowGroupInvites")?;
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let (repo, collection, rkey) = declaration_targets(&did)?;
    let record = serde_json::json!({
        "$type": CHAT_DECLARATION_COLLECTION,
        "allowIncoming": allow_incoming,
        "allowGroupInvites": allow_group_invites,
    })
    .try_into_unknown()
    .map_err(|error| AppError::Settings(error.to_string()))?;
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
        .map_err(AppError::Settings)?;
    Ok(ChatSettings {
        allow_incoming: allow_incoming.to_string(),
        allow_group_invites: allow_group_invites.to_string(),
    })
}

fn chat_notification_pref(pref: &Object<ChatPreferenceData>) -> ChatNotificationPref {
    ChatNotificationPref {
        include: pref.data.include.clone(),
        push: pref.data.push,
    }
}

fn map_chat_notification_prefs(prefs: &ChatNotificationPreferences) -> ChatNotificationPrefs {
    let data = &prefs.data;
    ChatNotificationPrefs {
        chat: chat_notification_pref(&data.chat),
        chat_request: chat_notification_pref(&data.chat_request),
    }
}

/// Fetch chat notification preferences from the chat service.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_chat_notification_prefs(
    agent: &ViewerAgent,
) -> Result<ChatNotificationPrefs, AppError> {
    let output = agent
        .chat_notification_get_preferences()
        .await
        .map_err(|error| AppError::Settings(error.to_string()))?;
    Ok(map_chat_notification_prefs(&output.preferences))
}

/// Update one chat notification preference and return all of them.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the input is invalid or the request fails.
pub async fn update_chat_notification_pref(
    agent: &ViewerAgent,
    input: ChatNotificationPrefInput,
) -> Result<ChatNotificationPrefs, AppError> {
    let name = input.name.trim();
    let include = validate_choice(
        &input.include,
        &["all", "follows"],
        "chat notification filter",
    )?;
    let pref: ChatPreference = ChatPreferenceData {
        include: include.to_string(),
        push: input.push,
    }
    .into();
    let mut data = chat_notification_put_preferences::InputData {
        chat: None,
        chat_request: None,
    };
    match name {
        "chat" => data.chat = Some(pref),
        "chatRequest" => data.chat_request = Some(pref),
        _ => {
            return Err(AppError::Settings(format!(
                "invalid chat notification type: {name}"
            )));
        }
    }
    let output = agent
        .chat_notification_put_preferences(data.into())
        .await
        .map_err(|error| AppError::Settings(error.to_string()))?;
    Ok(map_chat_notification_prefs(&output.preferences))
}

async fn load_preferences(agent: &ViewerAgent) -> Result<Vec<Union<PreferencesItem>>, AppError> {
    let output = agent
        .get_preferences(get_preferences::ParametersData {}.into())
        .await
        .map_err(AppError::Settings)?;
    Ok(output.preferences)
}

fn muted_word_item(word: &Object<MutedWordData>) -> MutedWordItem {
    MutedWordItem {
        id: word.data.id.clone().unwrap_or_default(),
        value: word.data.value.clone(),
        targets: word.data.targets.clone(),
        actor_target: word.data.actor_target.clone(),
    }
}

fn muted_words_from_preferences(
    preferences: &[Union<PreferencesItem>],
) -> Vec<Object<MutedWordData>> {
    let mut words = Vec::new();
    for preference in preferences {
        if let Union::Refs(PreferencesItem::MutedWordsPref(pref)) = preference {
            for item in &pref.data.items {
                words.push(item.clone());
            }
        }
    }
    words
}

fn replace_preferences(
    preferences: Vec<Union<PreferencesItem>>,
    matches: impl Fn(&Union<PreferencesItem>) -> bool,
    replacement: Union<PreferencesItem>,
) -> Vec<Union<PreferencesItem>> {
    let mut result: Vec<Union<PreferencesItem>> = preferences
        .into_iter()
        .filter(|preference| !matches(preference))
        .collect();
    result.push(replacement);
    result
}

/// Fetch the active account's muted words.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_muted_words(agent: &ViewerAgent) -> Result<Vec<MutedWordItem>, AppError> {
    let preferences = load_preferences(agent).await?;
    Ok(muted_words_from_preferences(&preferences)
        .iter()
        .map(muted_word_item)
        .collect())
}

/// Add a muted word and return the updated list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the word is invalid or the request fails.
pub async fn add_muted_word(
    agent: &ViewerAgent,
    value: &str,
) -> Result<Vec<MutedWordItem>, AppError> {
    let value = validate_muted_word(value)?;
    let preferences = load_preferences(agent).await?;
    let existing = muted_words_from_preferences(&preferences);
    if existing
        .iter()
        .any(|word| word.data.value.eq_ignore_ascii_case(&value))
    {
        return Ok(existing.iter().map(muted_word_item).collect());
    }
    let mut updated: Vec<Object<MutedWordData>> = existing;
    updated.push(
        MutedWordData {
            actor_target: Some("all".to_string()),
            expires_at: None,
            id: Some(generate_muted_word_id()),
            targets: vec!["content".to_string(), "tag".to_string()],
            value,
        }
        .into(),
    );
    let replacement = Union::Refs(PreferencesItem::MutedWordsPref(Box::new(
        MutedWordsPrefData {
            items: updated.clone(),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::MutedWordsPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    Ok(updated.iter().map(muted_word_item).collect())
}

/// Remove a muted word by id or value and return the updated list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn remove_muted_word(
    agent: &ViewerAgent,
    id_or_value: &str,
) -> Result<Vec<MutedWordItem>, AppError> {
    let target = id_or_value.trim();
    let preferences = load_preferences(agent).await?;
    let existing = muted_words_from_preferences(&preferences);
    let updated: Vec<Object<MutedWordData>> = existing
        .into_iter()
        .filter(|word| {
            word.data.id.as_deref() != Some(target) && !word.data.value.eq_ignore_ascii_case(target)
        })
        .collect();
    let replacement = Union::Refs(PreferencesItem::MutedWordsPref(Box::new(
        MutedWordsPrefData {
            items: updated.clone(),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::MutedWordsPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    Ok(updated.iter().map(muted_word_item).collect())
}

fn hidden_posts_from_preferences(preferences: &[Union<PreferencesItem>]) -> Vec<String> {
    let mut items = Vec::new();
    for preference in preferences {
        if let Union::Refs(PreferencesItem::HiddenPostsPref(pref)) = preference {
            items.extend(pref.data.items.clone());
        }
    }
    items
}

async fn save_hidden_posts(
    agent: &ViewerAgent,
    preferences: Vec<Union<PreferencesItem>>,
    items: Vec<String>,
) -> Result<Vec<String>, AppError> {
    let replacement = Union::Refs(PreferencesItem::HiddenPostsPref(Box::new(
        HiddenPostsPrefData {
            items: items.clone(),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::HiddenPostsPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    Ok(items)
}

fn validate_post_uri(uri: &str) -> Result<String, AppError> {
    let uri = uri.trim();
    if uri.is_empty() || uri.len() > 2048 || !uri.starts_with("at://") {
        Err(AppError::Settings("invalid post URI".into()))
    } else {
        Ok(uri.to_string())
    }
}

/// Fetch the posts hidden by the active account.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_hidden_posts(agent: &ViewerAgent) -> Result<Vec<String>, AppError> {
    let preferences = load_preferences(agent).await?;
    Ok(hidden_posts_from_preferences(&preferences))
}

/// Hide a post and return the updated hidden list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the URI is invalid or the request fails.
pub async fn hide_post(agent: &ViewerAgent, uri: &str) -> Result<Vec<String>, AppError> {
    let uri = validate_post_uri(uri)?;
    let preferences = load_preferences(agent).await?;
    let mut items = hidden_posts_from_preferences(&preferences);
    if !items.contains(&uri) {
        items.push(uri);
    }
    save_hidden_posts(agent, preferences, items).await
}

/// Remove a post from the hidden list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the URI is invalid or the request fails.
pub async fn unhide_post(agent: &ViewerAgent, uri: &str) -> Result<Vec<String>, AppError> {
    let uri = validate_post_uri(uri)?;
    let preferences = load_preferences(agent).await?;
    let items: Vec<String> = hidden_posts_from_preferences(&preferences)
        .into_iter()
        .filter(|item| item != &uri)
        .collect();
    save_hidden_posts(agent, preferences, items).await
}

/// Fetch home feed and thread display preferences.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_display_settings(agent: &ViewerAgent) -> Result<DisplaySettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let mut feed_view = FeedViewSettings {
        hide_replies: false,
        hide_replies_by_unfollowed: true,
        hide_reposts: false,
        hide_quote_posts: false,
    };
    let mut thread_sort = DEFAULT_THREAD_SORT.to_string();
    let mut fallback_feed_view: Option<FeedViewSettings> = None;
    let mut found_home_feed = false;
    for preference in &preferences {
        match preference {
            Union::Refs(PreferencesItem::FeedViewPref(pref)) => {
                let candidate = FeedViewSettings {
                    hide_replies: pref.data.hide_replies.unwrap_or(false),
                    hide_replies_by_unfollowed: pref
                        .data
                        .hide_replies_by_unfollowed
                        .unwrap_or(true),
                    hide_reposts: pref.data.hide_reposts.unwrap_or(false),
                    hide_quote_posts: pref.data.hide_quote_posts.unwrap_or(false),
                };
                if pref.data.feed == HOME_FEED_KEY {
                    feed_view = candidate;
                    found_home_feed = true;
                } else if fallback_feed_view.is_none() {
                    fallback_feed_view = Some(candidate);
                }
            }
            Union::Refs(PreferencesItem::ThreadViewPref(pref)) => {
                if let Some(sort) = &pref.data.sort {
                    sort.clone_into(&mut thread_sort);
                }
            }
            _ => {}
        }
    }
    if !found_home_feed && let Some(fallback) = fallback_feed_view {
        feed_view = fallback;
    }
    Ok(DisplaySettings {
        feed_view,
        thread_view: ThreadViewSettings { sort: thread_sort },
    })
}

/// Update home feed display preferences.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn update_feed_view_prefs(
    agent: &ViewerAgent,
    hide_replies: bool,
    hide_replies_by_unfollowed: bool,
    hide_reposts: bool,
    hide_quote_posts: bool,
) -> Result<DisplaySettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let hide_replies_by_like_count = preferences.iter().find_map(|preference| match preference {
        Union::Refs(PreferencesItem::FeedViewPref(pref)) if pref.data.feed == HOME_FEED_KEY => {
            pref.data.hide_replies_by_like_count
        }
        _ => None,
    });
    let replacement = Union::Refs(PreferencesItem::FeedViewPref(Box::new(
        FeedViewPrefData {
            feed: HOME_FEED_KEY.to_string(),
            hide_quote_posts: Some(hide_quote_posts),
            hide_replies: Some(hide_replies),
            hide_replies_by_like_count,
            hide_replies_by_unfollowed: Some(hide_replies_by_unfollowed),
            hide_reposts: Some(hide_reposts),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| {
            matches!(
                preference,
                Union::Refs(PreferencesItem::FeedViewPref(pref)) if pref.data.feed == HOME_FEED_KEY
            )
        },
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    fetch_display_settings(agent).await
}

/// Update thread sorting preference.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the sort is invalid or the request fails.
pub async fn update_thread_view_prefs(
    agent: &ViewerAgent,
    sort: &str,
) -> Result<DisplaySettings, AppError> {
    let sort = validate_choice(sort, &THREAD_SORTS, "thread sort")?;
    let preferences = load_preferences(agent).await?;
    let replacement = Union::Refs(PreferencesItem::ThreadViewPref(Box::new(
        ThreadViewPrefData {
            sort: Some(sort.to_string()),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::ThreadViewPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    fetch_display_settings(agent).await
}

/// Fetch adult content and label visibility preferences.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_content_settings(agent: &ViewerAgent) -> Result<ContentSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let mut adult_content_enabled = false;
    let mut labels = Vec::new();
    for preference in &preferences {
        match preference {
            Union::Refs(PreferencesItem::AdultContentPref(pref)) => {
                adult_content_enabled = pref.data.enabled;
            }
            Union::Refs(PreferencesItem::ContentLabelPref(pref))
                if pref.data.labeler_did.is_none() =>
            {
                labels.push(ContentLabelVisibility {
                    label: pref.data.label.clone(),
                    visibility: pref.data.visibility.clone(),
                });
            }
            _ => {}
        }
    }
    Ok(ContentSettings {
        adult_content_enabled,
        labels,
    })
}

/// Update the adult content preference.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn update_adult_content_pref(
    agent: &ViewerAgent,
    enabled: bool,
) -> Result<ContentSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let replacement = Union::Refs(PreferencesItem::AdultContentPref(Box::new(
        AdultContentPrefData { enabled }.into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| {
            matches!(
                preference,
                Union::Refs(PreferencesItem::AdultContentPref(_))
            )
        },
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    fetch_content_settings(agent).await
}

/// Update one global content label visibility preference.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the input is invalid or the request fails.
pub async fn update_content_label_pref(
    agent: &ViewerAgent,
    label: &str,
    visibility: &str,
) -> Result<ContentSettings, AppError> {
    let label = label.trim();
    if label.is_empty() || label.chars().count() > 64 {
        return Err(AppError::Settings("invalid content label".into()));
    }
    let visibility = validate_choice(visibility, &LABEL_VISIBILITIES, "label visibility")?;
    let preferences = load_preferences(agent).await?;
    let replacement = Union::Refs(PreferencesItem::ContentLabelPref(Box::new(
        ContentLabelPrefData {
            label: label.to_string(),
            labeler_did: None,
            visibility: visibility.to_string(),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| {
            matches!(
                preference,
                Union::Refs(PreferencesItem::ContentLabelPref(pref))
                    if pref.data.labeler_did.is_none() && pref.data.label == label
            )
        },
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    fetch_content_settings(agent).await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostInteractionSettings {
    pub reply_restriction: String,
}

const REPLY_RESTRICTIONS: [&str; 4] = ["everyone", "following", "mentioned", "nobody"];

fn reply_restriction_from_rules(
    rules: Option<&Vec<Union<PostInteractionSettingsPrefThreadgateAllowRulesItem>>>,
) -> String {
    let Some(rules) = rules else {
        return "everyone".to_string();
    };
    if rules.is_empty() {
        return "nobody".to_string();
    }
    for rule in rules {
        if let Union::Refs(item) = rule {
            match item {
                PostInteractionSettingsPrefThreadgateAllowRulesItem::AppBskyFeedThreadgateFollowingRule(_) => {
                    return "following".to_string();
                }
                PostInteractionSettingsPrefThreadgateAllowRulesItem::AppBskyFeedThreadgateMentionRule(_) => {
                    return "mentioned".to_string();
                }
                _ => {}
            }
        }
    }
    "everyone".to_string()
}

/// Fetch the default post interaction settings.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_post_interaction_settings(
    agent: &ViewerAgent,
) -> Result<PostInteractionSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let mut reply_restriction = "everyone".to_string();
    for preference in &preferences {
        if let Union::Refs(PreferencesItem::PostInteractionSettingsPref(pref)) = preference {
            reply_restriction =
                reply_restriction_from_rules(pref.data.threadgate_allow_rules.as_ref());
        }
    }
    Ok(PostInteractionSettings { reply_restriction })
}

/// Update the default reply restriction for new posts.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the restriction is invalid or the request fails.
pub async fn update_post_interaction_settings(
    agent: &ViewerAgent,
    reply_restriction: &str,
) -> Result<PostInteractionSettings, AppError> {
    let reply_restriction =
        validate_choice(reply_restriction, &REPLY_RESTRICTIONS, "reply restriction")?;
    let preferences = load_preferences(agent).await?;
    let mut postgate_embedding_rules = None;
    for preference in &preferences {
        if let Union::Refs(PreferencesItem::PostInteractionSettingsPref(pref)) = preference {
            pref.data
                .postgate_embedding_rules
                .clone_into(&mut postgate_embedding_rules);
        }
    }
    let threadgate_allow_rules = match reply_restriction {
        "nobody" => Some(Vec::new()),
        "following" => Some(vec![Union::Refs(
            PostInteractionSettingsPrefThreadgateAllowRulesItem::AppBskyFeedThreadgateFollowingRule(
                Box::new(FollowingRuleData {}.into()),
            ),
        )]),
        "mentioned" => Some(vec![Union::Refs(
            PostInteractionSettingsPrefThreadgateAllowRulesItem::AppBskyFeedThreadgateMentionRule(
                Box::new(MentionRuleData {}.into()),
            ),
        )]),
        _ => None,
    };
    let replacement = Union::Refs(PreferencesItem::PostInteractionSettingsPref(Box::new(
        PostInteractionSettingsPrefData {
            postgate_embedding_rules,
            threadgate_allow_rules,
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| {
            matches!(
                preference,
                Union::Refs(PreferencesItem::PostInteractionSettingsPref(_))
            )
        },
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    fetch_post_interaction_settings(agent).await
}

/// Account email details from `getSession`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountEmailInfo {
    pub email: Option<String>,
    pub email_auth_factor: bool,
    pub email_confirmed: bool,
}

const DEFAULT_PDS_ENDPOINT: &str = "https://bsky.social";
const MAX_REPO_EXPORT_BYTES: usize = 100 * 1024 * 1024;

fn resolve_pds_endpoint(did_doc: Option<&serde_json::Value>) -> String {
    did_doc
        .and_then(crate::atproto::pds::pds_endpoint_string)
        .unwrap_or_else(|| DEFAULT_PDS_ENDPOINT.to_string())
}

/// Fetch the account email and email-auth-factor status.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the session request fails.
pub async fn fetch_account_email_info(agent: &ViewerAgent) -> Result<AccountEmailInfo, AppError> {
    let session = agent.get_session().await.map_err(AppError::Settings)?;
    Ok(AccountEmailInfo {
        email: session.email,
        email_auth_factor: session.email_auth_factor.unwrap_or(false),
        email_confirmed: session.email_confirmed.unwrap_or(false),
    })
}

/// Toggle the email two-factor requirement without changing the address.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the email is invalid or the request fails.
pub async fn set_email_auth_factor(
    agent: &ViewerAgent,
    email: &str,
    enabled: bool,
) -> Result<AccountEmailInfo, AppError> {
    let email = email.trim();
    if email.is_empty() || email.len() > 320 || !email.contains('@') {
        return Err(AppError::Settings("invalid email".into()));
    }
    let input = update_email::InputData {
        email: email.to_string(),
        email_auth_factor: Some(enabled),
        token: None,
    };
    agent
        .update_email(input.into())
        .await
        .map_err(AppError::Settings)?;
    fetch_account_email_info(agent).await
}

/// Download the active account's repository as a base64 CAR export.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the export request fails or is too large.
pub async fn export_repo_car(agent: &ViewerAgent) -> Result<String, AppError> {
    let session = agent.get_session().await.map_err(AppError::Settings)?;
    let did = session.did.as_str().to_string();
    let did_doc = session
        .did_doc
        .as_ref()
        .and_then(|doc| serde_json::to_value(doc).ok());
    let endpoint = resolve_pds_endpoint(did_doc.as_ref());
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|error| AppError::Settings(error.to_string()))?;
    let response = client
        .get(format!("{endpoint}/xrpc/com.atproto.sync.getRepo"))
        .query(&[("did", did.as_str())])
        .send()
        .await
        .map_err(|error| AppError::Settings(error.to_string()))?;
    if !response.status().is_success() {
        return Err(AppError::Settings(format!(
            "repo export failed: {}",
            response.status()
        )));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| AppError::Settings(error.to_string()))?;
    if bytes.is_empty() {
        return Err(AppError::Settings("repo export is empty".into()));
    }
    if bytes.len() > MAX_REPO_EXPORT_BYTES {
        return Err(AppError::Settings("repo export is too large".into()));
    }
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

fn validate_labeler_did(did: &str) -> Result<Did, AppError> {
    Did::new(did.trim().to_string()).map_err(|_| AppError::Settings("invalid labeler DID".into()))
}

fn labeler_dids_from_preferences(preferences: &[Union<PreferencesItem>]) -> Vec<Did> {
    let mut dids: Vec<Did> = Vec::new();
    for preference in preferences {
        if let Union::Refs(PreferencesItem::LabelersPref(pref)) = preference {
            for item in &pref.data.labelers {
                if !dids.iter().any(|did| did == &item.data.did) {
                    dids.push(item.data.did.clone());
                }
            }
        }
    }
    dids
}

async fn save_labeler_dids(
    agent: &ViewerAgent,
    preferences: Vec<Union<PreferencesItem>>,
    dids: Vec<Did>,
) -> Result<(), AppError> {
    let labelers = dids
        .into_iter()
        .map(|did| LabelerPrefItemData { did }.into())
        .collect();
    let replacement = Union::Refs(PreferencesItem::LabelersPref(Box::new(
        LabelersPrefData { labelers }.into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::LabelersPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)
}

fn map_labeler_view(
    view: Union<atrium_api::app::bsky::labeler::get_services::OutputViewsItem>,
) -> Option<LabelerSummary> {
    use atrium_api::app::bsky::labeler::get_services::OutputViewsItem;
    let creator = match view {
        Union::Refs(OutputViewsItem::AppBskyLabelerDefsLabelerView(view)) => view.data.creator.data,
        Union::Refs(OutputViewsItem::AppBskyLabelerDefsLabelerViewDetailed(view)) => {
            view.data.creator.data
        }
        _ => return None,
    };
    Some(LabelerSummary {
        did: creator.did.as_ref().to_string(),
        handle: creator.handle.as_ref().to_string(),
        display_name: creator.display_name,
        description: creator.description,
        avatar: creator.avatar.filter(|url| is_http_url(url)),
    })
}

/// Fetch the labeler services subscribed by the active account.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the requests fail.
pub async fn fetch_subscribed_labelers(
    agent: &ViewerAgent,
) -> Result<Vec<LabelerSummary>, AppError> {
    let preferences = load_preferences(agent).await?;
    let dids = labeler_dids_from_preferences(&preferences);
    if dids.is_empty() {
        return Ok(Vec::new());
    }
    let params = atrium_api::app::bsky::labeler::get_services::ParametersData {
        detailed: Some(false),
        dids,
    };
    let output = agent
        .get_labeler_services(params.into())
        .await
        .map_err(AppError::Settings)?;
    Ok(output
        .views
        .into_iter()
        .filter_map(map_labeler_view)
        .collect())
}

/// Subscribe to a labeler by DID or handle and return the updated list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the labeler cannot be resolved or saved.
pub async fn subscribe_labeler(
    agent: &ViewerAgent,
    input: &str,
) -> Result<Vec<LabelerSummary>, AppError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::Settings("invalid labeler".into()));
    }
    let did = if trimmed
        .get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("did:"))
    {
        validate_labeler_did(&format!("did:{}", &trimmed[4..]))?
    } else {
        agent
            .resolve_handle(trimmed.trim_start_matches('@'))
            .await
            .map_err(AppError::Settings)?
    };
    let preferences = load_preferences(agent).await?;
    let mut dids = labeler_dids_from_preferences(&preferences);
    if !dids.iter().any(|item| item == &did) {
        dids.push(did);
    }
    save_labeler_dids(agent, preferences, dids).await?;
    fetch_subscribed_labelers(agent).await
}

/// Unsubscribe from a labeler DID and return the updated list.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the labeler DID is invalid or saving fails.
pub async fn unsubscribe_labeler(
    agent: &ViewerAgent,
    did: &str,
) -> Result<Vec<LabelerSummary>, AppError> {
    let target = validate_labeler_did(did)?;
    let preferences = load_preferences(agent).await?;
    let dids: Vec<Did> = labeler_dids_from_preferences(&preferences)
        .into_iter()
        .filter(|item| item != &target)
        .collect();
    save_labeler_dids(agent, preferences, dids).await?;
    fetch_subscribed_labelers(agent).await
}

/// List app passwords for the active account.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_app_passwords(agent: &ViewerAgent) -> Result<Vec<AppPasswordSummary>, AppError> {
    let output = agent
        .list_app_passwords()
        .await
        .map_err(AppError::Settings)?;
    Ok(output
        .passwords
        .into_iter()
        .map(|password| AppPasswordSummary {
            name: password.data.name.clone(),
            created_at: password.data.created_at.as_str().to_string(),
            privileged: password.data.privileged.unwrap_or(false),
        })
        .collect())
}

/// Create a new app password.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the name is invalid or the request fails.
pub async fn create_app_password_for_account(
    agent: &ViewerAgent,
    name: &str,
) -> Result<CreatedAppPassword, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(AppError::Settings("invalid app password name".into()));
    }
    let input = create_app_password::InputData {
        name: name.to_string(),
        privileged: Some(false),
    };
    let created = agent
        .create_app_password(input.into())
        .await
        .map_err(AppError::Settings)?;
    Ok(CreatedAppPassword {
        name: created.data.name.clone(),
        password: created.data.password.clone(),
        created_at: created.data.created_at.as_str().to_string(),
        privileged: created.data.privileged.unwrap_or(false),
    })
}

/// Revoke an app password by name.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the name is invalid or the request fails.
pub async fn revoke_app_password_for_account(
    agent: &ViewerAgent,
    name: &str,
) -> Result<Vec<AppPasswordSummary>, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Settings("invalid app password name".into()));
    }
    agent
        .revoke_app_password(name)
        .await
        .map_err(AppError::Settings)?;
    fetch_app_passwords(agent).await
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InterestsSettings {
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificationSettings {
    pub hide_badges: bool,
}

const MAX_INTEREST_TAGS: usize = 24;

fn clean_interest_tags(tags: Vec<String>) -> Result<Vec<String>, String> {
    let mut cleaned: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag.trim().to_ascii_lowercase();
        if tag.is_empty() {
            continue;
        }
        let valid = tag.len() <= 32
            && tag
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid {
            return Err("invalid interest tag".into());
        }
        if !cleaned.contains(&tag) {
            cleaned.push(tag);
        }
        if cleaned.len() >= MAX_INTEREST_TAGS {
            break;
        }
    }
    Ok(cleaned)
}

/// Fetch the active account's interest tags.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_interests_settings(agent: &ViewerAgent) -> Result<InterestsSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let mut settings = InterestsSettings {
        tags: Vec::new(),
        updated_at: None,
    };
    for preference in &preferences {
        if let Union::Refs(PreferencesItem::InterestsPref(pref)) = preference {
            pref.data.tags.clone_into(&mut settings.tags);
            settings.updated_at = pref
                .data
                .updated_at
                .as_ref()
                .map(|value| value.as_str().to_string());
        }
    }
    Ok(settings)
}

/// Replace the active account's interest tags.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when a tag is invalid or the request fails.
pub async fn update_interests_settings(
    agent: &ViewerAgent,
    tags: Vec<String>,
) -> Result<InterestsSettings, AppError> {
    let tags = clean_interest_tags(tags).map_err(AppError::Settings)?;
    let preferences = load_preferences(agent).await?;
    let updated_at = Datetime::now();
    let replacement = Union::Refs(PreferencesItem::InterestsPref(Box::new(
        InterestsPrefData {
            tags: tags.clone(),
            updated_at: Some(updated_at.clone()),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| matches!(preference, Union::Refs(PreferencesItem::InterestsPref(_))),
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    Ok(InterestsSettings {
        tags,
        updated_at: Some(updated_at.as_str().to_string()),
    })
}

/// Fetch whether verification badges should be hidden.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn fetch_verification_settings(
    agent: &ViewerAgent,
) -> Result<VerificationSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let mut hide_badges = false;
    for preference in &preferences {
        if let Union::Refs(PreferencesItem::VerificationPrefs(pref)) = preference {
            hide_badges = pref.data.hide_badges.unwrap_or(false);
        }
    }
    Ok(VerificationSettings { hide_badges })
}

/// Update whether verification badges should be hidden.
///
/// # Errors
///
/// Returns [`AppError::Settings`] when the request fails.
pub async fn update_verification_settings(
    agent: &ViewerAgent,
    hide_badges: bool,
) -> Result<VerificationSettings, AppError> {
    let preferences = load_preferences(agent).await?;
    let replacement = Union::Refs(PreferencesItem::VerificationPrefs(Box::new(
        VerificationPrefsData {
            hide_badges: Some(hide_badges),
        }
        .into(),
    )));
    let next = replace_preferences(
        preferences,
        |preference| {
            matches!(
                preference,
                Union::Refs(PreferencesItem::VerificationPrefs(_))
            )
        },
        replacement,
    );
    agent
        .put_preferences(
            atrium_api::app::bsky::actor::put_preferences::InputData { preferences: next }.into(),
        )
        .await
        .map_err(AppError::Settings)?;
    Ok(VerificationSettings { hide_badges })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_allow_and_visibility_values() {
        assert!(validate_choice("all", &ALLOW_VALUES, "x").is_ok());
        assert!(validate_choice("following", &ALLOW_VALUES, "x").is_ok());
        assert!(validate_choice("none", &ALLOW_VALUES, "x").is_ok());
        assert!(validate_choice("nobody", &ALLOW_VALUES, "x").is_err());
        assert!(validate_choice("hide", &LABEL_VISIBILITIES, "x").is_ok());
        assert!(validate_choice("ignore", &LABEL_VISIBILITIES, "x").is_err());
        assert!(validate_choice("random", &THREAD_SORTS, "x").is_ok());
        assert!(validate_choice("new", &THREAD_SORTS, "x").is_err());
    }

    #[test]
    fn rejects_empty_muted_words() {
        assert!(validate_muted_word("  ").is_err());
        assert!(validate_muted_word(&"a".repeat(101)).is_err());
        assert_eq!(validate_muted_word(" spoil ").unwrap(), "spoil");
    }

    #[test]
    fn parses_labeler_preferences() {
        let preferences: Vec<Union<PreferencesItem>> =
            vec![Union::Refs(PreferencesItem::LabelersPref(Box::new(
                LabelersPrefData {
                    labelers: vec![
                        LabelerPrefItemData {
                            did: Did::new("did:plc:labeler".into()).unwrap(),
                        }
                        .into(),
                    ],
                }
                .into(),
            )))];
        let dids = labeler_dids_from_preferences(&preferences);
        assert_eq!(dids.len(), 1);
        assert_eq!(dids[0].as_ref(), "did:plc:labeler");
        assert!(validate_labeler_did("not-a-did").is_err());
    }

    #[test]
    fn resolves_pds_endpoint_from_did_doc() {
        let doc = serde_json::json!({
            "service": [
                {"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": "https://pds.example/"}
            ]
        });
        assert_eq!(
            crate::atproto::pds::pds_endpoint_string(&doc).as_deref(),
            Some("https://pds.example")
        );
        let invalid = serde_json::json!({
            "service": [{"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": "javascript:alert(1)"}]
        });
        assert_eq!(crate::atproto::pds::pds_endpoint_string(&invalid), None);
        assert_eq!(resolve_pds_endpoint(None), "https://bsky.social");
    }

    #[test]
    fn cleans_interest_tags() {
        let cleaned = clean_interest_tags(vec![
            " Art ".into(),
            "art".into(),
            String::new(),
            "video-games".into(),
        ])
        .expect("valid tags");
        assert_eq!(cleaned, vec!["art", "video-games"]);
        assert!(clean_interest_tags(vec!["bad tag".into()]).is_err());
    }

    #[test]
    fn maps_chat_notification_preferences() {
        let prefs: ChatNotificationPreferences = serde_json::from_value(serde_json::json!({
            "chat": {"include": "all", "push": true},
            "chatRequest": {"include": "follows", "push": false}
        }))
        .expect("valid chat notification preferences");
        let mapped = map_chat_notification_prefs(&prefs);
        assert_eq!(mapped.chat.include, "all");
        assert!(mapped.chat.push);
        assert_eq!(mapped.chat_request.include, "follows");
        assert!(!mapped.chat_request.push);
    }
}
