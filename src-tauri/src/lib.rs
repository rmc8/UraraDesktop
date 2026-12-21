mod atproto;
mod auth;
mod desktop;
mod error;

use std::sync::Arc;

use atproto::explorer::{ExplorerStreamControl, RecordPage, RecordView};

use atproto::{
    actions, chat, moderation, poll, settings, social, standard_site, starter_pack, stream,
    timeline,
};

use atproto::chat::{
    ChatJoinLink, ChatJoinRequestPage, ChatLogPage, ChatMemberPage, ChatMessage, ChatUnreadCounts,
    ConvoPage, ConvoSummary, GroupJoinResult, MessagePage,
};
use atproto::poll::TokimekiPoll;
use atproto::social::{
    ActorListPage, ActorSearchPage, NotificationPage, ProfileSummary, ThreadView,
};
use atproto::standard_site::StandardSiteArticle;
use atproto::stream::StreamControl;
use atproto::timeline::{
    ListMemberPage, SavedFeedPreferenceInput, SavedFeedSummary, SavedListSummary, TimelineFeed,
    TimelinePage,
};
use auth::{AccountSummary, AuthService, OAuthCallbackPayload};
use error::AppError;
use tauri::State;
use tokio::sync::{Mutex, OnceCell};

#[derive(Default)]
struct AppState {
    auth: OnceCell<Arc<AuthService>>,
    stream: Mutex<Option<StreamControl>>,
    explorer_stream: Mutex<Option<ExplorerStreamControl>>,
}

async fn auth_service(
    app: tauri::AppHandle,
    state: &State<'_, AppState>,
) -> Result<Arc<AuthService>, AppError> {
    state
        .auth
        .get_or_try_init(|| async { Box::pin(AuthService::initialize(app)).await.map(Arc::new) })
        .await
        .cloned()
}

#[tauri::command]
async fn oauth_start(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = auth_service(app, &state).await?;
    service.start().await
}

#[tauri::command]
async fn password_login(
    identifier: String,
    password: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AccountSummary, AppError> {
    stream::stop(&state.stream).await;
    let service = auth_service(app, &state).await?;
    service.sign_in_with_password(&identifier, &password).await
}

#[tauri::command]
async fn oauth_complete(
    callback: OAuthCallbackPayload,
    state: State<'_, AppState>,
) -> Result<AccountSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::OAuthNotStarted)?;
    let account = service.complete(callback).await?;
    stream::stop(&state.stream).await;
    Ok(account)
}

#[tauri::command]
async fn list_accounts(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<AccountSummary>, AppError> {
    let service = auth_service(app, &state).await?;
    Ok(service.accounts().await)
}

#[tauri::command]
async fn switch_account(
    did: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AccountSummary, AppError> {
    let service = auth_service(app, &state).await?;
    let previous = service.current_account().await.map(|account| account.did);
    let account = service.switch_account(did).await?;
    if previous.as_deref() != Some(account.did.as_str()) {
        stream::stop(&state.stream).await;
    }
    Ok(account)
}

#[tauri::command]
async fn refresh_session(state: State<'_, AppState>) -> Result<AccountSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    service.refresh_session().await
}

#[tauri::command]
async fn get_auth_kind(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    let Some(service) = state.auth.get() else {
        return Ok(None);
    };
    Ok(service.active_auth_kind().await.map(str::to_string))
}

#[tauri::command]
async fn oauth_current_account(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<AccountSummary>, AppError> {
    let service = auth_service(app, &state).await?;
    Ok(service.current_account().await)
}

#[tauri::command]
async fn oauth_logout(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    stream::stop(&state.stream).await;
    let service = auth_service(app, &state).await?;
    service.sign_out().await
}

#[tauri::command]
async fn remove_account(did: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let Some(service) = state.auth.get() else {
        return Ok(());
    };
    let active = service
        .current_account()
        .await
        .is_some_and(|account| account.did == did);
    if active {
        stream::stop(&state.stream).await;
    }
    service.remove_account(&did).await
}

#[tauri::command]
async fn get_timeline(
    feed: TimelineFeed,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<TimelinePage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::fetch_timeline(&agent, feed, cursor).await
}

#[tauri::command]
async fn list_explore_feeds(
    state: State<'_, AppState>,
) -> Result<Vec<timeline::ExploreFeedSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::fetch_explore_feeds(&agent).await
}

#[tauri::command]
async fn list_saved_feeds(state: State<'_, AppState>) -> Result<Vec<SavedFeedSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::fetch_saved_feeds(&agent).await
}

#[tauri::command]
async fn update_saved_feeds(
    items: Vec<SavedFeedPreferenceInput>,
    state: State<'_, AppState>,
) -> Result<Vec<SavedFeedSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::update_saved_feeds(&agent, items).await
}

#[tauri::command]
async fn list_saved_lists(state: State<'_, AppState>) -> Result<Vec<SavedListSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::fetch_saved_lists(&agent).await
}

#[tauri::command]
async fn create_list(
    name: String,
    description: String,
    purpose: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::create_list(&agent, &name, &description, purpose.as_deref()).await
}

#[tauri::command]
async fn update_list(
    uri: String,
    name: String,
    description: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::update_list(&agent, &uri, &name, &description).await
}

#[tauri::command]
async fn delete_list(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::delete_list(&agent, &uri).await
}

#[tauri::command]
async fn get_list_members(
    uri: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ListMemberPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::fetch_list_members(&agent, &uri, cursor).await
}

#[tauri::command]
async fn add_list_member(
    uri: String,
    actor: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::add_list_member(&agent, &uri, &actor).await
}

#[tauri::command]
async fn remove_list_member(item: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::remove_list_member(&agent, &item).await
}

#[tauri::command]
async fn get_notifications(
    cursor: Option<String>,
    priority: Option<bool>,
    state: State<'_, AppState>,
) -> Result<NotificationPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_notifications(&agent, cursor, priority.unwrap_or(false)).await
}

#[tauri::command]
async fn get_profile(
    actor: String,
    state: State<'_, AppState>,
) -> Result<ProfileSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_profile(&agent, &actor).await
}

#[tauri::command]
async fn get_tokimeki_poll(
    poll_uri: String,
    state: State<'_, AppState>,
) -> Result<TokimekiPoll, AppError> {
    let viewer = match state.auth.get() {
        Some(service) => service
            .viewer_agent()
            .await?
            .did()
            .await
            .map(|did| did.as_str().to_string()),
        None => None,
    };
    poll::fetch_poll(&poll_uri, viewer.as_deref()).await
}

#[tauri::command]
async fn vote_tokimeki_poll(
    poll_uri: String,
    poll_cid: String,
    option_index: usize,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    poll::vote(&agent, &poll_uri, &poll_cid, option_index).await
}

#[tauri::command]
async fn unvote_tokimeki_poll(
    vote_uri: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    poll::unvote(&agent, &vote_uri).await
}

#[tauri::command]
async fn list_standard_site_articles(
    actor: String,
    state: State<'_, AppState>,
) -> Result<Vec<StandardSiteArticle>, AppError> {
    state.auth.get().ok_or(AppError::NotAuthenticated)?;
    standard_site::fetch_profile_articles(&actor).await
}

#[tauri::command]
async fn get_author_feed(
    actor: String,
    cursor: Option<String>,
    filter: Option<String>,
    state: State<'_, AppState>,
) -> Result<TimelinePage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_author_feed(&agent, &actor, cursor, filter.as_deref()).await
}

#[tauri::command]
async fn search_posts(
    query: String,
    cursor: Option<String>,
    filters: Option<social::SearchPostsFilters>,
    state: State<'_, AppState>,
) -> Result<TimelinePage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::search_posts(&agent, &query, cursor, filters.unwrap_or_default()).await
}

#[tauri::command]
async fn search_actors(
    query: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ActorSearchPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::search_actors(&agent, &query, cursor).await
}

#[tauri::command]
async fn get_follows(
    actor: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_follows(&agent, &actor, cursor).await
}

#[tauri::command]
async fn get_followers(
    actor: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_followers(&agent, &actor, cursor).await
}

#[tauri::command]
async fn get_known_followers(
    actor: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_known_followers(&agent, &actor, cursor).await
}

#[tauri::command]
async fn set_activity_subscription(
    actor: String,
    post: bool,
    reply: bool,
    state: State<'_, AppState>,
) -> Result<social::ActivitySubscriptionSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::set_activity_subscription(&agent, &actor, post, reply).await
}

#[tauri::command]
async fn get_activity_subscriptions(
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_activity_subscriptions(&agent, cursor).await
}

#[tauri::command]
async fn get_moderation_lists(
    state: State<'_, AppState>,
) -> Result<Vec<moderation::ModerationListSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::fetch_moderation_lists(&agent).await
}

#[tauri::command]
async fn mute_moderation_list(list: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::mute_list(&agent, &list).await
}

#[tauri::command]
async fn unmute_moderation_list(list: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::unmute_list(&agent, &list).await
}

#[tauri::command]
async fn block_moderation_list(
    list: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::block_list(&agent, &list).await
}

#[tauri::command]
async fn unblock_moderation_list(
    block_uri: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::unblock_list(&agent, &block_uri).await
}

#[tauri::command]
async fn get_unread_count(state: State<'_, AppState>) -> Result<i64, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_unread_count(&agent).await
}

#[tauri::command]
async fn update_notifications_seen(state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::mark_notifications_seen(&agent).await
}

#[tauri::command]
async fn get_chat_log(
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ChatLogPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_chat_log(&agent, cursor).await
}

#[tauri::command]
async fn list_convos(
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ConvoPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_convos(&agent, cursor).await
}

#[tauri::command]
async fn list_convo_requests(
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ConvoPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_convo_requests(&agent, cursor).await
}

#[tauri::command]
async fn accept_convo(convo: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::accept_message_request(&agent, &convo).await
}

#[tauri::command]
async fn get_messages(
    convo: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<MessagePage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_messages(&agent, &convo, cursor).await
}

#[tauri::command]
async fn send_message(
    convo: String,
    text: String,
    reply_to: Option<String>,
    state: State<'_, AppState>,
) -> Result<ChatMessage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::send_chat_message(&agent, &convo, &text, reply_to.as_deref()).await
}

#[tauri::command]
async fn delete_message_for_self(
    convo: String,
    message: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::delete_message_for_self(&agent, &convo, &message).await
}

#[tauri::command]
async fn mark_convo_read(
    convo: String,
    message: Option<String>,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::mark_convo_read(&agent, &convo, message).await
}

#[tauri::command]
async fn start_convo(member: String, state: State<'_, AppState>) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_convo_for_member(&agent, &member).await
}

#[tauri::command]
async fn get_chat_unread_counts(state: State<'_, AppState>) -> Result<ChatUnreadCounts, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_chat_unread_counts(&agent).await
}

#[tauri::command]
async fn add_message_reaction(
    convo: String,
    message: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<ChatMessage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::add_message_reaction(&agent, &convo, &message, &value).await
}

#[tauri::command]
async fn remove_message_reaction(
    convo: String,
    message: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<ChatMessage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::remove_message_reaction(&agent, &convo, &message, &value).await
}

#[tauri::command]
async fn create_group_chat(
    name: String,
    members: Vec<String>,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::create_group_chat(&agent, &name, &members).await
}

#[tauri::command]
async fn get_convo_members(
    convo: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ChatMemberPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_convo_members(&agent, &convo, cursor).await
}

#[tauri::command]
async fn add_group_members(
    convo: String,
    members: Vec<String>,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::add_group_chat_members(&agent, &convo, &members).await
}

#[tauri::command]
async fn remove_group_member(
    convo: String,
    member: String,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::remove_group_chat_member(&agent, &convo, &member).await
}

#[tauri::command]
async fn edit_group_name(
    convo: String,
    name: String,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::rename_group_chat(&agent, &convo, &name).await
}

#[tauri::command]
async fn leave_convo(convo: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::leave_chat_convo(&agent, &convo).await
}

#[tauri::command]
async fn set_group_locked(
    convo: String,
    locked: bool,
    state: State<'_, AppState>,
) -> Result<chat::ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::set_group_locked(&agent, &convo, locked).await
}

#[tauri::command]
async fn set_convo_muted(
    convo: String,
    muted: bool,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::set_convo_muted(&agent, &convo, muted).await
}

#[tauri::command]
async fn create_group_join_link(
    convo: String,
    join_rule: String,
    require_approval: bool,
    state: State<'_, AppState>,
) -> Result<ChatJoinLink, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::create_group_join_link(&agent, &convo, &join_rule, require_approval).await
}

#[tauri::command]
async fn edit_group_join_link(
    convo: String,
    join_rule: String,
    require_approval: bool,
    state: State<'_, AppState>,
) -> Result<ChatJoinLink, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::edit_group_join_link(&agent, &convo, &join_rule, require_approval).await
}

#[tauri::command]
async fn enable_group_join_link(
    convo: String,
    state: State<'_, AppState>,
) -> Result<ChatJoinLink, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::enable_group_join_link(&agent, &convo).await
}

#[tauri::command]
async fn disable_group_join_link(
    convo: String,
    state: State<'_, AppState>,
) -> Result<ChatJoinLink, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::disable_group_join_link(&agent, &convo).await
}

#[tauri::command]
async fn list_join_requests(
    convo: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<ChatJoinRequestPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::fetch_join_requests(&agent, &convo, cursor).await
}

#[tauri::command]
async fn approve_join_request(
    convo: String,
    member: String,
    state: State<'_, AppState>,
) -> Result<ConvoSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::approve_group_join_request(&agent, &convo, &member).await
}

#[tauri::command]
async fn reject_join_request(
    convo: String,
    member: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::reject_group_join_request(&agent, &convo, &member).await
}

#[tauri::command]
async fn mark_join_requests_read(
    convo: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::mark_join_requests_read(&agent, &convo).await
}

#[tauri::command]
async fn join_group(link: String, state: State<'_, AppState>) -> Result<GroupJoinResult, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::request_join_group(&agent, &link).await
}

#[tauri::command]
async fn withdraw_join_request(convo: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    chat::withdraw_group_join_request(&agent, &convo).await
}

#[tauri::command]
async fn get_post_thread(uri: String, state: State<'_, AppState>) -> Result<ThreadView, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_thread(&agent, &uri).await
}

#[tauri::command]
async fn set_thread_muted(
    root: String,
    muted: bool,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::set_thread_muted(&agent, &root, muted).await
}

#[tauri::command]
async fn create_report(
    input: social::ReportInput,
    state: State<'_, AppState>,
) -> Result<i64, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::create_content_report(&agent, &input).await
}

#[tauri::command]
async fn get_post_likes(
    uri: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<social::ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_post_likes(&agent, &uri, cursor).await
}

#[tauri::command]
async fn get_post_reposts(
    uri: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<social::ActorListPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_post_reposts(&agent, &uri, cursor).await
}

#[tauri::command]
async fn get_post_quotes(
    uri: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<timeline::TimelinePage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_post_quotes(&agent, &uri, cursor).await
}

#[tauri::command]
async fn get_actor_feeds(
    actor: String,
    state: State<'_, AppState>,
) -> Result<Vec<social::ActorFeedSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_actor_feeds(&agent, &actor).await
}

#[tauri::command]
async fn get_actor_lists(
    actor: String,
    state: State<'_, AppState>,
) -> Result<Vec<social::ActorListSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_actor_lists(&agent, &actor).await
}

#[tauri::command]
async fn get_actor_starter_packs(
    actor: String,
    state: State<'_, AppState>,
) -> Result<Vec<starter_pack::StarterPackSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    starter_pack::fetch_actor_starter_packs(&agent, &actor).await
}

#[tauri::command]
async fn get_starter_pack(
    uri: String,
    state: State<'_, AppState>,
) -> Result<starter_pack::StarterPackDetail, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    Box::pin(starter_pack::fetch_starter_pack(&agent, &uri)).await
}

#[tauri::command]
async fn create_starter_pack(
    name: String,
    description: String,
    members: Option<Vec<String>>,
    state: State<'_, AppState>,
) -> Result<starter_pack::CreatedStarterPack, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    starter_pack::create_starter_pack(
        &agent,
        &name,
        &description,
        members.as_deref().unwrap_or(&[]),
    )
    .await
}

#[tauri::command]
async fn delete_starter_pack(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    starter_pack::delete_starter_pack(&agent, &uri).await
}

#[tauri::command]
async fn follow_starter_pack(
    uri: String,
    state: State<'_, AppState>,
) -> Result<starter_pack::FollowStarterPackResult, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    starter_pack::follow_starter_pack(&agent, &uri).await
}

#[tauri::command]
async fn like_post(
    uri: String,
    cid: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::like_post(&agent, &uri, &cid).await
}

#[tauri::command]
async fn unlike_post(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::unlike_post(&agent, &uri).await
}

#[tauri::command]
async fn repost_post(
    uri: String,
    cid: String,
    state: State<'_, AppState>,
) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::repost_post(&agent, &uri, &cid).await
}

#[tauri::command]
async fn unrepost_post(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::unrepost_post(&agent, &uri).await
}

#[tauri::command]
async fn bookmark_post(
    uri: String,
    cid: String,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::bookmark_post(&agent, &uri, &cid).await
}

#[tauri::command]
async fn unbookmark_post(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::unbookmark_post(&agent, &uri).await
}

#[tauri::command]
async fn update_profile(
    input: actions::ProfileUpdateInput,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::update_profile(&agent, &input).await
}

#[tauri::command]
async fn set_pinned_post(
    uri: Option<String>,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::set_pinned_post(&agent, uri.as_deref()).await
}

#[tauri::command]
async fn update_profile_links(
    links: Vec<actions::ProfileLinkInput>,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::update_profile_links(&agent, &links).await
}

#[tauri::command]
async fn mute_actor(actor: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::mute_actor(&agent, &actor).await
}

#[tauri::command]
async fn unmute_actor(actor: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::unmute_actor(&agent, &actor).await
}

#[tauri::command]
async fn block_actor(did: String, state: State<'_, AppState>) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::block_actor(&agent, &did).await
}

#[tauri::command]
async fn unblock_actor(block_uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::unblock_actor(&agent, &block_uri).await
}

#[tauri::command]
async fn list_mutes(state: State<'_, AppState>) -> Result<Vec<social::ActorSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::list_mutes(&agent).await
}

#[tauri::command]
async fn list_blocks(
    state: State<'_, AppState>,
) -> Result<Vec<moderation::BlockedActor>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    moderation::list_blocks(&agent).await
}

#[tauri::command]
async fn toggle_standard_site_reaction(
    subject_uri: String,
    publication: bool,
    current_uri: Option<String>,
    state: State<'_, AppState>,
) -> Result<Option<String>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::toggle_standard_site_reaction(
        &agent,
        &subject_uri,
        publication,
        current_uri.as_deref(),
    )
    .await
}

#[tauri::command]
#[expect(
    clippy::too_many_arguments,
    reason = "Tauri command mirrors the frontend compose payload"
)]
async fn create_post(
    text: String,
    reply_root: Option<actions::PostReference>,
    reply_parent: Option<actions::PostReference>,
    quote: Option<actions::PostReference>,
    images: Option<Vec<actions::PostImageInput>>,
    video: Option<actions::PostVideoInput>,
    external: Option<actions::PostExternalInput>,
    poll: Option<actions::PollInput>,
    langs: Option<Vec<String>>,
    reply_restriction: Option<String>,
    allow_quotes: Option<bool>,
    self_labels: Option<Vec<String>>,
    state: State<'_, AppState>,
) -> Result<actions::CreatedPost, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::create_post(
        &agent,
        &text,
        reply_root.as_ref(),
        reply_parent.as_ref(),
        quote.as_ref(),
        images.as_deref().unwrap_or(&[]),
        video.as_ref(),
        external.as_ref(),
        poll.as_ref(),
        langs.as_deref(),
        reply_restriction.as_deref(),
        allow_quotes,
        self_labels.as_deref(),
    )
    .await
}

#[tauri::command]
async fn fetch_link_card(url: String) -> Result<actions::LinkCardPreview, AppError> {
    actions::fetch_link_card(&url).await
}

#[tauri::command]
async fn translate_text(text: String, target_lang: String) -> Result<String, AppError> {
    atproto::translate::translate_text(&text, &target_lang).await
}

#[tauri::command]
async fn edit_post(
    uri: String,
    text: String,
    langs: Option<Vec<String>>,
    alts: Option<Vec<String>>,
    self_labels: Option<Vec<String>>,
    state: State<'_, AppState>,
) -> Result<actions::CreatedPost, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::edit_post(
        &agent,
        &uri,
        &text,
        langs.as_deref(),
        alts.as_deref(),
        self_labels.as_deref(),
    )
    .await
}

#[tauri::command]
async fn get_post_edit_target(
    uri: String,
    state: State<'_, AppState>,
) -> Result<actions::PostEditTarget, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::fetch_post_edit_target(&agent, &uri).await
}

#[tauri::command]
async fn get_post_versions(
    uri: String,
    state: State<'_, AppState>,
) -> Result<Vec<timeline::TimelinePost>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    timeline::fetch_post_versions(&agent, &uri).await
}

#[tauri::command]
async fn get_post_gates(
    uri: String,
    state: State<'_, AppState>,
) -> Result<actions::PostGates, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::fetch_post_gates(&agent, &uri).await
}

#[tauri::command]
async fn update_post_gates(
    uri: String,
    reply_restriction: String,
    allow_quotes: bool,
    state: State<'_, AppState>,
) -> Result<actions::PostGates, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::update_post_gates(&agent, &uri, &reply_restriction, allow_quotes).await
}

#[tauri::command]
async fn delete_post(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::delete_post(&agent, &uri).await
}

#[tauri::command]
async fn follow_actor(did: String, state: State<'_, AppState>) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::follow_actor(&agent, &did).await
}

#[tauri::command]
async fn unfollow_actor(uri: String, state: State<'_, AppState>) -> Result<(), AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    actions::unfollow_actor(&agent, &uri).await
}

#[tauri::command]
async fn start_following_stream(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = auth_service(app.clone(), &state).await?;
    let agent = service.viewer_agent().await?;
    stream::start(app, &state.stream, agent).await;
    Ok(())
}

#[tauri::command]
async fn stop_following_stream(state: State<'_, AppState>) -> Result<(), AppError> {
    stream::stop(&state.stream).await;
    Ok(())
}

#[tauri::command]
async fn restart_following_stream(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    let service = auth_service(app.clone(), &state).await?;
    let agent = service.viewer_agent().await?;
    stream::restart(app, &state.stream, agent).await;
    Ok(())
}

#[tauri::command]
async fn get_chat_settings(state: State<'_, AppState>) -> Result<settings::ChatSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_chat_settings(&agent).await
}

#[tauri::command]
async fn get_chat_notification_prefs(
    state: State<'_, AppState>,
) -> Result<settings::ChatNotificationPrefs, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_chat_notification_prefs(&agent).await
}

#[tauri::command]
async fn update_chat_notification_pref(
    input: settings::ChatNotificationPrefInput,
    state: State<'_, AppState>,
) -> Result<settings::ChatNotificationPrefs, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_chat_notification_pref(&agent, input).await
}

#[tauri::command]
async fn set_chat_settings(
    allow_incoming: String,
    allow_group_invites: String,
    state: State<'_, AppState>,
) -> Result<settings::ChatSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_chat_settings(&agent, &allow_incoming, &allow_group_invites).await
}

#[tauri::command]
async fn get_notification_prefs(
    state: State<'_, AppState>,
) -> Result<settings::AppNotificationPrefs, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_notification_prefs(&agent).await
}

#[tauri::command]
async fn update_notification_pref(
    input: settings::NotificationPrefInput,
    state: State<'_, AppState>,
) -> Result<settings::AppNotificationPrefs, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_notification_pref(&agent, input).await
}

#[tauri::command]
async fn get_muted_words(
    state: State<'_, AppState>,
) -> Result<Vec<settings::MutedWordItem>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_muted_words(&agent).await
}

#[tauri::command]
async fn add_muted_word(
    value: String,
    state: State<'_, AppState>,
) -> Result<Vec<settings::MutedWordItem>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::add_muted_word(&agent, &value).await
}

#[tauri::command]
async fn remove_muted_word(
    id_or_value: String,
    state: State<'_, AppState>,
) -> Result<Vec<settings::MutedWordItem>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::remove_muted_word(&agent, &id_or_value).await
}

#[tauri::command]
async fn get_post_interaction_prefs(
    state: State<'_, AppState>,
) -> Result<settings::PostInteractionSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_post_interaction_settings(&agent).await
}

#[tauri::command]
async fn update_post_interaction_prefs(
    reply_restriction: String,
    state: State<'_, AppState>,
) -> Result<settings::PostInteractionSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_post_interaction_settings(&agent, &reply_restriction).await
}

#[tauri::command]
async fn get_hidden_posts(state: State<'_, AppState>) -> Result<Vec<String>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_hidden_posts(&agent).await
}

#[tauri::command]
async fn hide_post(uri: String, state: State<'_, AppState>) -> Result<Vec<String>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::hide_post(&agent, &uri).await
}

#[tauri::command]
async fn unhide_post(uri: String, state: State<'_, AppState>) -> Result<Vec<String>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::unhide_post(&agent, &uri).await
}

#[tauri::command]
async fn get_display_settings(
    state: State<'_, AppState>,
) -> Result<settings::DisplaySettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_display_settings(&agent).await
}

#[tauri::command]
async fn update_feed_view_prefs(
    hide_replies: bool,
    hide_replies_by_unfollowed: bool,
    hide_reposts: bool,
    hide_quote_posts: bool,
    state: State<'_, AppState>,
) -> Result<settings::DisplaySettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_feed_view_prefs(
        &agent,
        hide_replies,
        hide_replies_by_unfollowed,
        hide_reposts,
        hide_quote_posts,
    )
    .await
}

#[tauri::command]
async fn update_thread_view_prefs(
    sort: String,
    state: State<'_, AppState>,
) -> Result<settings::DisplaySettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_thread_view_prefs(&agent, &sort).await
}

#[tauri::command]
async fn get_content_settings(
    state: State<'_, AppState>,
) -> Result<settings::ContentSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_content_settings(&agent).await
}

#[tauri::command]
async fn update_adult_content_pref(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<settings::ContentSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_adult_content_pref(&agent, enabled).await
}

#[tauri::command]
async fn update_content_label_pref(
    label: String,
    visibility: String,
    state: State<'_, AppState>,
) -> Result<settings::ContentSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_content_label_pref(&agent, &label, &visibility).await
}

#[tauri::command]
async fn get_interests_settings(
    state: State<'_, AppState>,
) -> Result<settings::InterestsSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_interests_settings(&agent).await
}

#[tauri::command]
async fn update_interests_settings(
    tags: Vec<String>,
    state: State<'_, AppState>,
) -> Result<settings::InterestsSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_interests_settings(&agent, tags).await
}

#[tauri::command]
async fn get_verification_settings(
    state: State<'_, AppState>,
) -> Result<settings::VerificationSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_verification_settings(&agent).await
}

#[tauri::command]
async fn update_verification_settings(
    hide_badges: bool,
    state: State<'_, AppState>,
) -> Result<settings::VerificationSettings, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::update_verification_settings(&agent, hide_badges).await
}

#[tauri::command]
async fn explore_record(uri: String, state: State<'_, AppState>) -> Result<RecordView, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    atproto::explorer::fetch_record(&agent, &uri).await
}

#[tauri::command]
async fn explore_collection(
    repo: String,
    collection: String,
    cursor: Option<String>,
    state: State<'_, AppState>,
) -> Result<RecordPage, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    atproto::explorer::fetch_collection_records(&agent, &repo, &collection, cursor).await
}

#[tauri::command]
async fn start_explorer_stream(
    collection: Option<String>,
    did: Option<String>,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), AppError> {
    atproto::explorer::start_explorer_stream(app, &state.explorer_stream, collection, did).await;
    Ok(())
}

#[tauri::command]
async fn stop_explorer_stream(state: State<'_, AppState>) -> Result<(), AppError> {
    atproto::explorer::stop_explorer_stream(&state.explorer_stream).await;
    Ok(())
}

#[tauri::command]
async fn get_atmosphere_apps(
    category: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<social::AtmosphereApp>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    social::fetch_atmosphere_apps(&agent, category).await
}

#[tauri::command]
async fn get_bsky_status() -> atproto::status::BskyStatusResponse {
    atproto::status::fetch_bsky_status().await
}

#[tauri::command]
async fn search_starter_packs(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<starter_pack::StarterPackSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    starter_pack::search_starter_packs(&agent, &query).await
}

#[tauri::command]
async fn list_subscribed_labelers(
    state: State<'_, AppState>,
) -> Result<Vec<settings::LabelerSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_subscribed_labelers(&agent).await
}

#[tauri::command]
async fn subscribe_labeler(
    input: String,
    state: State<'_, AppState>,
) -> Result<Vec<settings::LabelerSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::subscribe_labeler(&agent, &input).await
}

#[tauri::command]
async fn unsubscribe_labeler(
    did: String,
    state: State<'_, AppState>,
) -> Result<Vec<settings::LabelerSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::unsubscribe_labeler(&agent, &did).await
}

#[tauri::command]
async fn get_account_email_info(
    state: State<'_, AppState>,
) -> Result<settings::AccountEmailInfo, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_account_email_info(&agent).await
}

#[tauri::command]
async fn update_email_auth_factor(
    email: String,
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<settings::AccountEmailInfo, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::set_email_auth_factor(&agent, &email, enabled).await
}

#[tauri::command]
async fn export_repo_car(state: State<'_, AppState>) -> Result<String, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::export_repo_car(&agent).await
}

#[tauri::command]
async fn list_app_passwords(
    state: State<'_, AppState>,
) -> Result<Vec<settings::AppPasswordSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::fetch_app_passwords(&agent).await
}

#[tauri::command]
async fn create_app_password(
    name: String,
    state: State<'_, AppState>,
) -> Result<settings::CreatedAppPassword, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::create_app_password_for_account(&agent, &name).await
}

#[tauri::command]
async fn revoke_app_password(
    name: String,
    state: State<'_, AppState>,
) -> Result<Vec<settings::AppPasswordSummary>, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    let agent = service.viewer_agent().await?;
    settings::revoke_app_password_for_account(&agent, &name).await
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]
fn update_tray_unread(count: u32, tooltip: String, app: tauri::AppHandle) {
    desktop::set_tray_unread(&app, count, &tooltip);
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]
fn show_desktop_notification(
    id: i32,
    title: String,
    body: String,
    target: String,
    subject: Option<String>,
    app: tauri::AppHandle,
) -> Result<(), AppError> {
    desktop::show_desktop_notification(&app, id, &title, &body, &target, subject.as_deref())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[expect(
    clippy::too_many_lines,
    reason = "Tauri setup and command registration live together in run()"
)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .setup(|app| {
            desktop::init(app)?;
            Ok(())
        })
        .on_window_event(desktop::handle_window_event)
        .invoke_handler(tauri::generate_handler![
            oauth_start,
            password_login,
            oauth_complete,
            refresh_session,
            get_auth_kind,
            oauth_current_account,
            list_accounts,
            remove_account,
            switch_account,
            oauth_logout,
            get_timeline,
            list_explore_feeds,
            list_saved_feeds,
            update_saved_feeds,
            list_saved_lists,
            create_list,
            update_list,
            delete_list,
            get_list_members,
            add_list_member,
            remove_list_member,
            get_notifications,
            get_profile,
            list_standard_site_articles,
            get_tokimeki_poll,
            vote_tokimeki_poll,
            unvote_tokimeki_poll,
            get_author_feed,
            search_posts,
            search_actors,
            get_follows,
            get_followers,
            get_known_followers,
            set_activity_subscription,
            get_activity_subscriptions,
            get_unread_count,
            update_notifications_seen,
            get_chat_log,
            list_convos,
            list_convo_requests,
            accept_convo,
            get_messages,
            send_message,
            delete_message_for_self,
            mark_convo_read,
            start_convo,
            get_chat_unread_counts,
            add_message_reaction,
            remove_message_reaction,
            create_group_chat,
            get_convo_members,
            add_group_members,
            remove_group_member,
            edit_group_name,
            leave_convo,
            set_group_locked,
            set_convo_muted,
            create_group_join_link,
            edit_group_join_link,
            enable_group_join_link,
            disable_group_join_link,
            list_join_requests,
            approve_join_request,
            reject_join_request,
            mark_join_requests_read,
            join_group,
            withdraw_join_request,
            get_post_thread,
            set_thread_muted,
            create_report,
            get_post_likes,
            get_post_reposts,
            get_post_quotes,
            get_actor_feeds,
            get_actor_lists,
            get_actor_starter_packs,
            get_starter_pack,
            follow_starter_pack,
            create_starter_pack,
            delete_starter_pack,
            like_post,
            unlike_post,
            repost_post,
            unrepost_post,
            bookmark_post,
            unbookmark_post,
            toggle_standard_site_reaction,
            update_profile,
            set_pinned_post,
            update_profile_links,
            mute_actor,
            unmute_actor,
            block_actor,
            unblock_actor,
            list_mutes,
            get_moderation_lists,
            mute_moderation_list,
            unmute_moderation_list,
            block_moderation_list,
            unblock_moderation_list,
            list_blocks,
            get_chat_settings,
            get_chat_notification_prefs,
            update_chat_notification_pref,
            set_chat_settings,
            get_notification_prefs,
            update_notification_pref,
            get_muted_words,
            add_muted_word,
            remove_muted_word,
            get_post_interaction_prefs,
            update_post_interaction_prefs,
            get_hidden_posts,
            hide_post,
            unhide_post,
            get_display_settings,
            update_feed_view_prefs,
            update_thread_view_prefs,
            get_content_settings,
            get_interests_settings,
            update_interests_settings,
            get_verification_settings,
            update_verification_settings,
            update_adult_content_pref,
            update_content_label_pref,
            list_app_passwords,
            create_app_password,
            revoke_app_password,
            get_account_email_info,
            update_email_auth_factor,
            export_repo_car,
            list_subscribed_labelers,
            subscribe_labeler,
            unsubscribe_labeler,
            search_starter_packs,
            get_bsky_status,
            get_atmosphere_apps,
            explore_record,
            explore_collection,
            start_explorer_stream,
            stop_explorer_stream,
            update_tray_unread,
            show_desktop_notification,
            create_post,
            translate_text,
            fetch_link_card,
            edit_post,
            get_post_edit_target,
            get_post_versions,
            get_post_gates,
            update_post_gates,
            delete_post,
            follow_actor,
            unfollow_actor,
            start_following_stream,
            stop_following_stream,
            restart_following_stream
        ])
        .build(tauri::generate_context!());

    match result {
        Ok(app) => app.run(|app, event| match event {
            tauri::RunEvent::Exit => desktop::save_window_state(app),
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => desktop::show_main_window(app),
            _ => {}
        }),
        Err(error) => {
            eprintln!("Urara Desktop failed to start: {error}");
            std::process::exit(1);
        }
    }
}
