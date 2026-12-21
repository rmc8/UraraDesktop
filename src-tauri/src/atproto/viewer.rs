use std::sync::Arc;

use atrium_common::store::Store;

use atrium_api::agent::Agent;
use atrium_api::agent::atp_agent::{CredentialSession, store::MemorySessionStore};
use atrium_api::agent::bluesky::AtprotoServiceType;
use atrium_api::app::bsky::actor::{get_preferences, get_profile, put_preferences, search_actors};
use atrium_api::app::bsky::bookmark::{create_bookmark, delete_bookmark, get_bookmarks};
use atrium_api::app::bsky::feed::{
    get_actor_feeds, get_actor_likes, get_author_feed, get_feed, get_feed_generators, get_likes,
    get_list_feed, get_post_thread, get_post_versions, get_posts, get_quotes, get_reposted_by,
    get_suggested_feeds, get_timeline, search_posts, search_posts_v2,
};
use atrium_api::app::bsky::graph::{
    get_actor_starter_packs, get_blocks, get_followers, get_follows, get_known_followers, get_list,
    get_list_blocks, get_list_mutes, get_lists, get_mutes, get_starter_pack, mute_actor,
    mute_actor_list, mute_thread, search_starter_packs, unmute_actor, unmute_actor_list,
    unmute_thread,
};
use atrium_api::app::bsky::labeler::get_services as labeler_get_services;
use atrium_api::app::bsky::notification::{
    get_preferences as notification_get_preferences,
    get_unread_count as notification_get_unread_count, list_activity_subscriptions,
    list_notifications, put_activity_subscription,
    put_preferences_v2 as notification_put_preferences_v2, update_seen as notification_update_seen,
};
use atrium_api::app::bsky::unspecced::{get_atmosphere_apps, get_popular_feed_generators};
use atrium_api::chat::bsky::convo::defs::MessageView;
use atrium_api::chat::bsky::convo::{
    accept_convo, add_reaction, delete_message_for_self, get_convo_for_members, get_convo_members,
    get_log, get_messages, get_unread_counts as get_convo_unread_counts, leave_convo, list_convos,
    lock_convo, mute_convo, remove_reaction, send_message, unlock_convo, unmute_convo, update_read,
};
use atrium_api::chat::bsky::group::{
    add_members as group_add_members, approve_join_request, create_group, create_join_link,
    disable_join_link, edit_group, edit_join_link, enable_join_link, list_join_requests,
    reject_join_request, remove_members as group_remove_members, request_join,
    update_join_requests_read, withdraw_join_request,
};
use atrium_api::chat::bsky::notification::get_preferences as chat_get_preferences;
use atrium_api::chat::bsky::notification::put_preferences as chat_put_preferences;
use atrium_api::com::atproto::identity::resolve_handle;
use atrium_api::com::atproto::moderation::create_report;
use atrium_api::com::atproto::repo::{
    create_record, delete_record, get_record, list_records, put_record,
};
use atrium_api::com::atproto::server::{
    create_app_password, get_service_auth, get_session, list_app_passwords, revoke_app_password,
    update_email,
};
use atrium_api::types::BlobRef;
use atrium_api::types::string::{Did, Handle};
use atrium_identity::did::CommonDidResolver;
use atrium_identity::handle::AtprotoHandleResolver;
use atrium_oauth::store::state::MemoryStateStore;
use atrium_oauth::{DefaultHttpClient, OAuthClient, OAuthSession};
use atrium_xrpc_client::reqwest::ReqwestClient;

use crate::atproto::xrpc_error::XrpcError;
use crate::auth::session_store::KeychainSessionStore;

const BSKY_PUBLIC_SERVICE: &str = "https://bsky.social";

fn optional_record_result<T>(
    result: Result<T, atrium_api::xrpc::Error<get_record::Error>>,
) -> Result<Option<T>, String> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) => {
            let error = XrpcError::from_atrium(error);
            if error.is_record_not_found() {
                Ok(None)
            } else {
                Err(error.to_string())
            }
        }
    }
}

fn extract_job_status(value: &serde_json::Value) -> &serde_json::Value {
    value.get("jobStatus").unwrap_or(value)
}

fn video_error_message(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("message")
                .or_else(|| value.get("error"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        })
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| "Video upload failed".to_string())
}

pub(crate) type HttpClient = DefaultHttpClient;
pub(crate) type DidResolver = CommonDidResolver<HttpClient>;
pub(crate) type HandleResolver =
    AtprotoHandleResolver<atrium_identity::handle::DohDnsTxtResolver<HttpClient>, HttpClient>;
pub(crate) type OAuth =
    OAuthClient<MemoryStateStore, KeychainSessionStore, DidResolver, HandleResolver>;
pub(crate) type Session =
    OAuthSession<HttpClient, DidResolver, HandleResolver, KeychainSessionStore>;

type PasswordSession = CredentialSession<MemorySessionStore, ReqwestClient>;
type OAuthAgent = Agent<Session>;
type PasswordAgent = Agent<PasswordSession>;

/// The authenticated AT Protocol client, backed by either OAuth 2.1 or the
/// optional app-password session used for manual testing.
#[derive(Clone)]
pub(crate) enum ViewerAgent {
    OAuth(Arc<OAuthAgent>),
    Password {
        agent: Arc<PasswordAgent>,
        store: MemorySessionStore,
    },
}

macro_rules! viewer_call {
    ($self:expr, $params:expr, $module:ident, $method:ident) => {{
        let result = match $self {
            ViewerAgent::OAuth(agent) => agent.api.app.bsky.$module.$method($params).await,
            ViewerAgent::Password { agent, .. } => {
                agent.api.app.bsky.$module.$method($params).await
            }
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }};
}

const BSKY_CHAT_SERVICE_DID: &str = "did:web:api.bsky.chat";

fn chat_service_did() -> Did {
    Did::new(BSKY_CHAT_SERVICE_DID.to_string()).expect("valid chat service DID")
}

macro_rules! chat_call {
    ($agent:expr, $method:ident $(, $arg:expr)*) => {{
        let api = $agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
        api.chat.bsky.convo.$method($($arg),*).await
    }};
}

macro_rules! chat_group_call {
    ($agent:expr, $method:ident $(, $arg:expr)*) => {{
        let api = $agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
        api.chat.bsky.group.$method($($arg),*).await
    }};
}

impl ViewerAgent {
    /// Sign in with a handle/DID and an app password.
    ///
    /// # Errors
    ///
    /// Returns the `createSession` error message as a string.
    pub async fn login_with_password(identifier: &str, password: &str) -> Result<Self, String> {
        let store = MemorySessionStore::default();
        let session =
            CredentialSession::new(ReqwestClient::new(BSKY_PUBLIC_SERVICE), store.clone());
        session
            .login(identifier, password)
            .await
            .map_err(|error| error.to_string())?;
        Ok(Self::Password {
            agent: Arc::new(Agent::new(session)),
            store,
        })
    }

    /// Refresh the active session's tokens.
    ///
    /// OAuth sessions rely on `ATrium`'s guarded refresh triggered by an
    /// invalid-token response. App-password sessions force a `refreshSession`
    /// call and persist the rotated tokens back into the session store.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn refresh_session(&self) -> Result<(), String> {
        match self {
            Self::OAuth(_) => self.get_session().await.map(|_| ()),
            Self::Password { agent, store } => {
                let output = agent
                    .api
                    .com
                    .atproto
                    .server
                    .refresh_session()
                    .await
                    .map_err(|error| error.to_string())?;
                let Some(mut session) = store.get(&()).await.map_err(|error| error.to_string())?
                else {
                    return Err("session store is empty".to_string());
                };
                session.access_jwt = output.data.access_jwt;
                session.refresh_jwt = output.data.refresh_jwt;
                session.did = output.data.did;
                session.handle = output.data.handle;
                session.did_doc = output.data.did_doc;
                store
                    .set((), session)
                    .await
                    .map_err(|error| error.to_string())?;
                Ok(())
            }
        }
    }

    /// Validate the current session; `ATrium` refreshes expired tokens here.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_session(&self) -> Result<get_session::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.server.get_session().await,
            Self::Password { agent, .. } => agent.api.com.atproto.server.get_session().await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// Update the account email or its auth-factor setting.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn update_email(&self, input: update_email::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.server.update_email(input).await,
            Self::Password { agent, .. } => agent.api.com.atproto.server.update_email(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    pub async fn did(&self) -> Option<Did> {
        match self {
            Self::OAuth(agent) => agent.did().await,
            Self::Password { agent, .. } => agent.did().await,
        }
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_profile(
        &self,
        params: get_profile::Parameters,
    ) -> Result<get_profile::Output, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.actor.get_profile(params).await,
            Self::Password { agent, .. } => agent.api.app.bsky.actor.get_profile(params).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_timeline(
        &self,
        params: get_timeline::Parameters,
    ) -> Result<get_timeline::OutputData, String> {
        viewer_call!(self, params, feed, get_timeline)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_feed(
        &self,
        params: get_feed::Parameters,
    ) -> Result<get_feed::OutputData, String> {
        viewer_call!(self, params, feed, get_feed)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_posts(
        &self,
        params: get_posts::Parameters,
    ) -> Result<get_posts::OutputData, String> {
        viewer_call!(self, params, feed, get_posts)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_bookmarks(
        &self,
        params: get_bookmarks::Parameters,
    ) -> Result<get_bookmarks::OutputData, String> {
        viewer_call!(self, params, bookmark, get_bookmarks)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn list_activity_subscriptions(
        &self,
        params: list_activity_subscriptions::Parameters,
    ) -> Result<list_activity_subscriptions::OutputData, String> {
        viewer_call!(self, params, notification, list_activity_subscriptions)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn put_activity_subscription(
        &self,
        input: put_activity_subscription::Input,
    ) -> Result<put_activity_subscription::OutputData, String> {
        viewer_call!(self, input, notification, put_activity_subscription)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_preferences(
        &self,
        params: get_preferences::Parameters,
    ) -> Result<get_preferences::OutputData, String> {
        viewer_call!(self, params, actor, get_preferences)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn put_preferences(&self, input: put_preferences::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.actor.put_preferences(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.actor.put_preferences(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_labeler_services(
        &self,
        params: labeler_get_services::Parameters,
    ) -> Result<labeler_get_services::OutputData, String> {
        viewer_call!(self, params, labeler, get_services)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_feed_generators(
        &self,
        params: get_feed_generators::Parameters,
    ) -> Result<get_feed_generators::OutputData, String> {
        viewer_call!(self, params, feed, get_feed_generators)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_suggested_feeds(
        &self,
        params: get_suggested_feeds::Parameters,
    ) -> Result<get_suggested_feeds::OutputData, String> {
        viewer_call!(self, params, feed, get_suggested_feeds)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_popular_feed_generators(
        &self,
        params: get_popular_feed_generators::Parameters,
    ) -> Result<get_popular_feed_generators::OutputData, String> {
        viewer_call!(self, params, unspecced, get_popular_feed_generators)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_atmosphere_apps(
        &self,
        params: get_atmosphere_apps::Parameters,
    ) -> Result<get_atmosphere_apps::OutputData, String> {
        viewer_call!(self, params, unspecced, get_atmosphere_apps)
    }

    /// Fetch Atmosphere apps directly from the `AppView` using a PDS
    /// service-auth token when the PDS proxy rejects an OAuth session.
    ///
    /// # Errors
    ///
    /// Returns the XRPC or transport error message as a string.
    pub async fn get_atmosphere_apps_direct(
        &self,
        params: get_atmosphere_apps::Parameters,
    ) -> Result<get_atmosphere_apps::OutputData, String> {
        let exp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| {
                i64::try_from(duration.as_secs())
                    .unwrap_or(i64::MAX)
                    .saturating_add(1800)
            });
        let lxm = atrium_api::types::string::Nsid::new(
            "app.bsky.unspecced.getAtmosphereApps".to_string(),
        )
        .map_err(std::string::ToString::to_string)?;
        let input = get_service_auth::ParametersData {
            aud: "did:web:api.bsky.app".to_string(),
            exp: Some(exp),
            lxm: Some(lxm),
        };
        let token = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .get_service_auth(input.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .get_service_auth(input.into())
                    .await
            }
        }
        .map(|output| output.data.token)
        .map_err(|error| error.to_string())?;

        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|error| error.to_string())?;
        let mut request = client
            .get("https://api.bsky.app/xrpc/app.bsky.unspecced.getAtmosphereApps")
            .bearer_auth(token);
        if let Some(category) = params.data.category.as_deref() {
            request = request.query(&[("category", category)]);
        }
        let response = request.send().await.map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("{status}: {body}"));
        }
        response
            .json::<get_atmosphere_apps::OutputData>()
            .await
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_actor_likes(
        &self,
        params: get_actor_likes::Parameters,
    ) -> Result<get_actor_likes::OutputData, String> {
        viewer_call!(self, params, feed, get_actor_likes)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_list_feed(
        &self,
        params: get_list_feed::Parameters,
    ) -> Result<get_list_feed::OutputData, String> {
        viewer_call!(self, params, feed, get_list_feed)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_lists(
        &self,
        params: get_lists::Parameters,
    ) -> Result<get_lists::OutputData, String> {
        viewer_call!(self, params, graph, get_lists)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_list(
        &self,
        params: get_list::Parameters,
    ) -> Result<get_list::OutputData, String> {
        viewer_call!(self, params, graph, get_list)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_follows(
        &self,
        params: get_follows::Parameters,
    ) -> Result<get_follows::OutputData, String> {
        viewer_call!(self, params, graph, get_follows)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_followers(
        &self,
        params: get_followers::Parameters,
    ) -> Result<get_followers::OutputData, String> {
        viewer_call!(self, params, graph, get_followers)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_known_followers(
        &self,
        params: get_known_followers::Parameters,
    ) -> Result<get_known_followers::OutputData, String> {
        viewer_call!(self, params, graph, get_known_followers)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn resolve_handle(&self, handle: &str) -> Result<Did, String> {
        let handle = handle.parse::<Handle>().map_err(ToString::to_string)?;
        let params = resolve_handle::ParametersData { handle };
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .com
                    .atproto
                    .identity
                    .resolve_handle(params.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .com
                    .atproto
                    .identity
                    .resolve_handle(params.into())
                    .await
            }
        };
        result
            .map(|output| output.data.did)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_notifications(
        &self,
        params: list_notifications::Parameters,
    ) -> Result<list_notifications::OutputData, String> {
        viewer_call!(self, params, notification, list_notifications)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_notification_preferences(
        &self,
    ) -> Result<notification_get_preferences::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .get_preferences(notification_get_preferences::ParametersData {}.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .get_preferences(notification_get_preferences::ParametersData {}.into())
                    .await
            }
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn put_notification_preferences(
        &self,
        input: notification_put_preferences_v2::Input,
    ) -> Result<notification_put_preferences_v2::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .put_preferences_v2(input)
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .put_preferences_v2(input)
                    .await
            }
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn list_app_passwords(&self) -> Result<list_app_passwords::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.server.list_app_passwords().await,
            Self::Password { agent, .. } => agent.api.com.atproto.server.list_app_passwords().await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_app_password(
        &self,
        input: create_app_password::Input,
    ) -> Result<create_app_password::Output, String> {
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .create_app_password(input)
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .create_app_password(input)
                    .await
            }
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn revoke_app_password(&self, name: &str) -> Result<(), String> {
        let input = revoke_app_password::InputData {
            name: name.to_string(),
        };
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .revoke_app_password(input.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .revoke_app_password(input.into())
                    .await
            }
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_author_feed(
        &self,
        params: get_author_feed::Parameters,
    ) -> Result<get_author_feed::OutputData, String> {
        viewer_call!(self, params, feed, get_author_feed)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn search_posts(
        &self,
        params: search_posts::Parameters,
    ) -> Result<search_posts::OutputData, String> {
        viewer_call!(self, params, feed, search_posts)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn search_actors(
        &self,
        params: search_actors::Parameters,
    ) -> Result<search_actors::OutputData, String> {
        viewer_call!(self, params, actor, search_actors)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn list_records(
        &self,
        params: list_records::Parameters,
    ) -> Result<list_records::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.list_records(params).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.list_records(params).await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn search_posts_v2(
        &self,
        params: search_posts_v2::Parameters,
    ) -> Result<search_posts_v2::OutputData, String> {
        viewer_call!(self, params, feed, search_posts_v2)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_post_versions(
        &self,
        params: get_post_versions::Parameters,
    ) -> Result<get_post_versions::OutputData, String> {
        viewer_call!(self, params, feed, get_post_versions)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_post_thread(
        &self,
        params: get_post_thread::Parameters,
    ) -> Result<get_post_thread::OutputData, String> {
        viewer_call!(self, params, feed, get_post_thread)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_bookmark(&self, input: create_bookmark::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.bookmark.create_bookmark(input).await,
            Self::Password { agent, .. } => {
                agent.api.app.bsky.bookmark.create_bookmark(input).await
            }
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn delete_bookmark(&self, input: delete_bookmark::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.bookmark.delete_bookmark(input).await,
            Self::Password { agent, .. } => {
                agent.api.app.bsky.bookmark.delete_bookmark(input).await
            }
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_record(
        &self,
        input: create_record::Input,
    ) -> Result<create_record::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.create_record(input).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.create_record(input).await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn delete_record(&self, input: delete_record::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.delete_record(input).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.delete_record(input).await,
        };
        result.map(|_| ()).map_err(|error| error.to_string())
    }

    /// Upload an image blob referenced by a post record.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_record(
        &self,
        parameters: get_record::Parameters,
    ) -> Result<get_record::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.get_record(parameters).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.get_record(parameters).await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// Fetch a record, returning `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string when the request fails for
    /// any reason other than a missing record.
    pub async fn get_record_optional(
        &self,
        parameters: get_record::Parameters,
    ) -> Result<Option<get_record::OutputData>, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.get_record(parameters).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.get_record(parameters).await,
        };
        optional_record_result(result).map(|output| output.map(|output| output.data))
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn put_record(
        &self,
        input: put_record::Input,
    ) -> Result<put_record::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.put_record(input).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.put_record(input).await,
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn mute_actor(&self, input: mute_actor::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.mute_actor(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.mute_actor(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn unmute_actor(&self, input: unmute_actor::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.unmute_actor(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.unmute_actor(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn mute_actor_list(&self, input: mute_actor_list::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.mute_actor_list(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.mute_actor_list(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn unmute_actor_list(&self, input: unmute_actor_list::Input) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.unmute_actor_list(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.unmute_actor_list(input).await,
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_list_mutes(
        &self,
        params: get_list_mutes::Parameters,
    ) -> Result<get_list_mutes::OutputData, String> {
        viewer_call!(self, params, graph, get_list_mutes)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_list_blocks(
        &self,
        params: get_list_blocks::Parameters,
    ) -> Result<get_list_blocks::OutputData, String> {
        viewer_call!(self, params, graph, get_list_blocks)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_mutes(
        &self,
        params: get_mutes::Parameters,
    ) -> Result<get_mutes::OutputData, String> {
        viewer_call!(self, params, graph, get_mutes)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_blocks(
        &self,
        params: get_blocks::Parameters,
    ) -> Result<get_blocks::OutputData, String> {
        viewer_call!(self, params, graph, get_blocks)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn upload_blob(&self, bytes: Vec<u8>) -> Result<BlobRef, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.repo.upload_blob(bytes).await,
            Self::Password { agent, .. } => agent.api.com.atproto.repo.upload_blob(bytes).await,
        };
        result
            .map(|output| output.data.blob)
            .map_err(|error| error.to_string())
    }

    /// Upload a video through Bluesky's video service and wait for the
    /// processing job to produce a blob reference.
    ///
    /// # Errors
    ///
    /// Returns the service error message as a string.
    #[expect(
        clippy::too_many_lines,
        reason = "Upload flow keeps service auth, upload, and job polling together"
    )]
    pub async fn upload_video(
        &self,
        bytes: Vec<u8>,
        mime_type: &str,
        name: &str,
    ) -> Result<serde_json::Value, String> {
        let did = self.did().await.ok_or("not authenticated")?;
        let session = self.get_session().await?;
        let host = session
            .did_doc
            .as_ref()
            .and_then(|doc| serde_json::to_value(doc).ok())
            .and_then(|doc| crate::atproto::pds::pds_host(&doc))
            .unwrap_or_else(|| "bsky.social".to_string());
        let exp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| {
                i64::try_from(duration.as_secs())
                    .unwrap_or(i64::MAX)
                    .saturating_add(1800)
            });
        let lxm = atrium_api::types::string::Nsid::new("com.atproto.repo.uploadBlob".to_string())
            .map_err(std::string::ToString::to_string)?;
        let input = get_service_auth::ParametersData {
            aud: format!("did:web:{host}"),
            exp: Some(exp),
            lxm: Some(lxm),
        };
        let token = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .get_service_auth(input.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .com
                    .atproto
                    .server
                    .get_service_auth(input.into())
                    .await
            }
        }
        .map(|output| output.data.token)
        .map_err(|error| error.to_string())?;

        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(10))
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .map_err(|error| error.to_string())?;
        let response = client
            .post("https://video.bsky.app/xrpc/app.bsky.video.uploadVideo")
            .query(&[("did", did.as_str()), ("name", name)])
            .bearer_auth(&token)
            .header(reqwest::header::CONTENT_TYPE, mime_type)
            .body(bytes)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !response.status().is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(video_error_message(&text));
        }
        let value: serde_json::Value = response.json().await.map_err(|error| error.to_string())?;
        let initial = extract_job_status(&value).clone();
        if let Some(blob) = initial.get("blob").filter(|blob| blob.is_object()) {
            return Ok(blob.clone());
        }
        let job_id = initial
            .get("jobId")
            .and_then(serde_json::Value::as_str)
            .ok_or("Video upload did not return a job ID")?
            .to_string();
        for _ in 0..45 {
            tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
            let status_response = client
                .get("https://video.bsky.app/xrpc/app.bsky.video.getJobStatus")
                .query(&[("jobId", job_id.as_str())])
                .send()
                .await
                .map_err(|error| error.to_string())?;
            if !status_response.status().is_success() {
                continue;
            }
            let status_value: serde_json::Value = status_response
                .json()
                .await
                .map_err(|error| error.to_string())?;
            let job = extract_job_status(&status_value);
            let state = job
                .get("state")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            if state == "JOB_STATE_FAILED" {
                let message = job
                    .get("error")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("Video processing failed");
                return Err(message.to_string());
            }
            if state == "JOB_STATE_COMPLETED"
                && let Some(blob) = job.get("blob").filter(|blob| blob.is_object())
            {
                return Ok(blob.clone());
            }
        }
        Err("Video processing timed out".to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_notification_unread_count(&self) -> Result<i64, String> {
        let params = notification_get_unread_count::ParametersData {
            priority: None,
            seen_at: None,
        };
        let result = match self {
            Self::OAuth(agent) => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .get_unread_count(params.into())
                    .await
            }
            Self::Password { agent, .. } => {
                agent
                    .api
                    .app
                    .bsky
                    .notification
                    .get_unread_count(params.into())
                    .await
            }
        };
        result
            .map(|output| output.data.count)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn update_notifications_seen(
        &self,
        input: notification_update_seen::Input,
    ) -> Result<(), String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.app.bsky.notification.update_seen(input).await,
            Self::Password { agent, .. } => {
                agent.api.app.bsky.notification.update_seen(input).await
            }
        };
        result.map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_convo_log(
        &self,
        params: get_log::Parameters,
    ) -> Result<get_log::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, get_log, params),
            Self::Password { agent, .. } => chat_call!(agent, get_log, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn list_convos(
        &self,
        params: list_convos::Parameters,
    ) -> Result<list_convos::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, list_convos, params),
            Self::Password { agent, .. } => chat_call!(agent, list_convos, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn accept_convo(
        &self,
        input: accept_convo::Input,
    ) -> Result<accept_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, accept_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, accept_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_messages(
        &self,
        params: get_messages::Parameters,
    ) -> Result<get_messages::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, get_messages, params),
            Self::Password { agent, .. } => chat_call!(agent, get_messages, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn send_message(&self, input: send_message::Input) -> Result<MessageView, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, send_message, input),
            Self::Password { agent, .. } => chat_call!(agent, send_message, input),
        };
        result.map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn delete_message_for_self(
        &self,
        input: delete_message_for_self::Input,
    ) -> Result<(), XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, delete_message_for_self, input),
            Self::Password { agent, .. } => chat_call!(agent, delete_message_for_self, input),
        };
        result.map(|_| ()).map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn update_read(
        &self,
        input: update_read::Input,
    ) -> Result<update_read::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, update_read, input),
            Self::Password { agent, .. } => chat_call!(agent, update_read, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_convo_for_members(
        &self,
        params: get_convo_for_members::Parameters,
    ) -> Result<get_convo_for_members::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, get_convo_for_members, params),
            Self::Password { agent, .. } => {
                chat_call!(agent, get_convo_for_members, params)
            }
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_convo_unread_counts(
        &self,
        params: get_convo_unread_counts::Parameters,
    ) -> Result<get_convo_unread_counts::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, get_unread_counts, params),
            Self::Password { agent, .. } => chat_call!(agent, get_unread_counts, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_convo_members(
        &self,
        params: get_convo_members::Parameters,
    ) -> Result<get_convo_members::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, get_convo_members, params),
            Self::Password { agent, .. } => chat_call!(agent, get_convo_members, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn add_reaction(&self, input: add_reaction::Input) -> Result<MessageView, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, add_reaction, input),
            Self::Password { agent, .. } => chat_call!(agent, add_reaction, input),
        };
        result
            .map(|output| output.data.message)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn remove_reaction(
        &self,
        input: remove_reaction::Input,
    ) -> Result<MessageView, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, remove_reaction, input),
            Self::Password { agent, .. } => chat_call!(agent, remove_reaction, input),
        };
        result
            .map(|output| output.data.message)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn leave_convo(
        &self,
        input: leave_convo::Input,
    ) -> Result<leave_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, leave_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, leave_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn lock_convo(
        &self,
        input: lock_convo::Input,
    ) -> Result<lock_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, lock_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, lock_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn unlock_convo(
        &self,
        input: unlock_convo::Input,
    ) -> Result<unlock_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, unlock_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, unlock_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn mute_convo(
        &self,
        input: mute_convo::Input,
    ) -> Result<mute_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, mute_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, mute_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn unmute_convo(
        &self,
        input: unmute_convo::Input,
    ) -> Result<unmute_convo::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_call!(agent, unmute_convo, input),
            Self::Password { agent, .. } => chat_call!(agent, unmute_convo, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// Fetch chat notification preferences over the chat service proxy.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn chat_notification_get_preferences(
        &self,
    ) -> Result<chat_get_preferences::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => {
                let api = agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
                api.chat.bsky.notification.get_preferences().await
            }
            Self::Password { agent, .. } => {
                let api = agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
                api.chat.bsky.notification.get_preferences().await
            }
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// Update chat notification preferences over the chat service proxy.
    ///
    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn chat_notification_put_preferences(
        &self,
        input: chat_put_preferences::Input,
    ) -> Result<chat_put_preferences::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => {
                let api = agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
                api.chat.bsky.notification.put_preferences(input).await
            }
            Self::Password { agent, .. } => {
                let api = agent.api_with_proxy(chat_service_did(), AtprotoServiceType::BskyChat);
                api.chat.bsky.notification.put_preferences(input).await
            }
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_likes(
        &self,
        params: get_likes::Parameters,
    ) -> Result<get_likes::OutputData, String> {
        viewer_call!(self, params, feed, get_likes)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_reposted_by(
        &self,
        params: get_reposted_by::Parameters,
    ) -> Result<get_reposted_by::OutputData, String> {
        viewer_call!(self, params, feed, get_reposted_by)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_quotes(
        &self,
        params: get_quotes::Parameters,
    ) -> Result<get_quotes::OutputData, String> {
        viewer_call!(self, params, feed, get_quotes)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_actor_feeds(
        &self,
        params: get_actor_feeds::Parameters,
    ) -> Result<get_actor_feeds::OutputData, String> {
        viewer_call!(self, params, feed, get_actor_feeds)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_starter_pack(
        &self,
        params: get_starter_pack::Parameters,
    ) -> Result<get_starter_pack::OutputData, String> {
        viewer_call!(self, params, graph, get_starter_pack)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn get_actor_starter_packs(
        &self,
        params: get_actor_starter_packs::Parameters,
    ) -> Result<get_actor_starter_packs::OutputData, String> {
        viewer_call!(self, params, graph, get_actor_starter_packs)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn search_starter_packs(
        &self,
        params: search_starter_packs::Parameters,
    ) -> Result<search_starter_packs::OutputData, String> {
        viewer_call!(self, params, graph, search_starter_packs)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn mute_thread(&self, input: mute_thread::Input) -> Result<(), String> {
        match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.mute_thread(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.mute_thread(input).await,
        }
        .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn unmute_thread(&self, input: unmute_thread::Input) -> Result<(), String> {
        match self {
            Self::OAuth(agent) => agent.api.app.bsky.graph.unmute_thread(input).await,
            Self::Password { agent, .. } => agent.api.app.bsky.graph.unmute_thread(input).await,
        }
        .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_report(
        &self,
        input: create_report::Input,
    ) -> Result<create_report::OutputData, String> {
        let result = match self {
            Self::OAuth(agent) => agent.api.com.atproto.moderation.create_report(input).await,
            Self::Password { agent, .. } => {
                agent.api.com.atproto.moderation.create_report(input).await
            }
        };
        result
            .map(|output| output.data)
            .map_err(|error| error.to_string())
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_group(
        &self,
        input: create_group::Input,
    ) -> Result<create_group::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, create_group, input),
            Self::Password { agent, .. } => chat_group_call!(agent, create_group, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn add_group_members(
        &self,
        input: group_add_members::Input,
    ) -> Result<group_add_members::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, add_members, input),
            Self::Password { agent, .. } => chat_group_call!(agent, add_members, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn remove_group_members(
        &self,
        input: group_remove_members::Input,
    ) -> Result<group_remove_members::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, remove_members, input),
            Self::Password { agent, .. } => chat_group_call!(agent, remove_members, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn edit_group(
        &self,
        input: edit_group::Input,
    ) -> Result<edit_group::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, edit_group, input),
            Self::Password { agent, .. } => chat_group_call!(agent, edit_group, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn create_join_link(
        &self,
        input: create_join_link::Input,
    ) -> Result<create_join_link::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, create_join_link, input),
            Self::Password { agent, .. } => chat_group_call!(agent, create_join_link, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn edit_join_link(
        &self,
        input: edit_join_link::Input,
    ) -> Result<edit_join_link::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, edit_join_link, input),
            Self::Password { agent, .. } => chat_group_call!(agent, edit_join_link, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn enable_join_link(
        &self,
        input: enable_join_link::Input,
    ) -> Result<enable_join_link::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, enable_join_link, input),
            Self::Password { agent, .. } => chat_group_call!(agent, enable_join_link, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn disable_join_link(
        &self,
        input: disable_join_link::Input,
    ) -> Result<disable_join_link::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, disable_join_link, input),
            Self::Password { agent, .. } => chat_group_call!(agent, disable_join_link, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn list_join_requests(
        &self,
        params: list_join_requests::Parameters,
    ) -> Result<list_join_requests::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, list_join_requests, params),
            Self::Password { agent, .. } => chat_group_call!(agent, list_join_requests, params),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn approve_join_request(
        &self,
        input: approve_join_request::Input,
    ) -> Result<approve_join_request::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, approve_join_request, input),
            Self::Password { agent, .. } => chat_group_call!(agent, approve_join_request, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn reject_join_request(
        &self,
        input: reject_join_request::Input,
    ) -> Result<reject_join_request::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, reject_join_request, input),
            Self::Password { agent, .. } => chat_group_call!(agent, reject_join_request, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn update_join_requests_read(
        &self,
        input: update_join_requests_read::Input,
    ) -> Result<update_join_requests_read::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, update_join_requests_read, input),
            Self::Password { agent, .. } => {
                chat_group_call!(agent, update_join_requests_read, input)
            }
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn request_join(
        &self,
        input: request_join::Input,
    ) -> Result<request_join::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, request_join, input),
            Self::Password { agent, .. } => chat_group_call!(agent, request_join, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }

    /// # Errors
    ///
    /// Returns the XRPC error message as a string.
    pub async fn withdraw_join_request(
        &self,
        input: withdraw_join_request::Input,
    ) -> Result<withdraw_join_request::OutputData, XrpcError> {
        let result = match self {
            Self::OAuth(agent) => chat_group_call!(agent, withdraw_join_request, input),
            Self::Password { agent, .. } => chat_group_call!(agent, withdraw_join_request, input),
        };
        result
            .map(|output| output.data)
            .map_err(XrpcError::from_atrium)
    }
}

#[cfg(test)]
mod upload_tests {
    use super::{extract_job_status, video_error_message};
    use crate::atproto::pds::pds_host;
    use serde_json::json;

    #[test]
    fn resolves_pds_host_from_did_doc() {
        let doc = json!({
            "service": [
                {"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": "https://pds.example.com"}
            ]
        });
        assert_eq!(pds_host(&doc), Some("pds.example.com".into()));
        assert_eq!(pds_host(&json!({})), None);
        assert_eq!(
            pds_host(&json!({
                "service": [{"id": "#atproto_labeler", "type": "AtprotoLabeler", "serviceEndpoint": "https://label.example.com"}]
            })),
            None
        );
        assert_eq!(
            pds_host(&json!({
                "service": [{"id": "#atproto_pds", "type": "AtprotoPersonalDataServer", "serviceEndpoint": "http://pds.example.com"}]
            })),
            None
        );
    }

    #[test]
    fn extracts_job_status_and_video_errors() {
        let wrapped = json!({"jobStatus": {"state": "JOB_STATE_COMPLETED"}});
        assert_eq!(extract_job_status(&wrapped)["state"], "JOB_STATE_COMPLETED");
        let direct = json!({"state": "JOB_STATE_FAILED"});
        assert_eq!(extract_job_status(&direct)["state"], "JOB_STATE_FAILED");
        assert_eq!(video_error_message("{\"message\":\"too big\"}"), "too big");
        assert_eq!(video_error_message("not json"), "Video upload failed");
    }
}

#[cfg(test)]
mod record_optional_tests {
    use super::optional_record_result;
    use atrium_api::com::atproto::repo::get_record;
    use atrium_api::xrpc::error::{ErrorResponseBody, XrpcError as AtriumXrpcError, XrpcErrorKind};
    use atrium_api::xrpc::http::StatusCode;

    fn error(kind: XrpcErrorKind<get_record::Error>) -> atrium_api::xrpc::Error<get_record::Error> {
        atrium_api::xrpc::Error::XrpcResponse(AtriumXrpcError {
            status: StatusCode::BAD_REQUEST,
            error: Some(kind),
        })
    }

    #[test]
    fn maps_missing_record_to_none() {
        let custom: Result<u8, _> = Err(error(XrpcErrorKind::Custom(
            get_record::Error::RecordNotFound(None),
        )));
        assert_eq!(optional_record_result(custom), Ok(None));

        let undefined: Result<u8, _> = Err(error(XrpcErrorKind::Undefined(ErrorResponseBody {
            error: Some("RecordNotFound".into()),
            message: None,
        })));
        assert_eq!(optional_record_result(undefined), Ok(None));
    }

    #[test]
    fn keeps_other_errors_and_ok_values() {
        let ok: Result<u8, _> = Ok(7);
        assert_eq!(optional_record_result(ok), Ok(Some(7)));

        let failure: Result<u8, _> = Err(error(XrpcErrorKind::Undefined(ErrorResponseBody {
            error: Some("InternalServerError".into()),
            message: None,
        })));
        assert!(optional_record_result(failure).is_err());
    }
}
