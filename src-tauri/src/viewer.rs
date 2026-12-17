use std::sync::Arc;

use atrium_common::store::Store;

use atrium_api::agent::Agent;
use atrium_api::agent::atp_agent::{CredentialSession, store::MemorySessionStore};
use atrium_api::app::bsky::actor::{get_preferences, get_profile, search_actors};
use atrium_api::app::bsky::bookmark::{create_bookmark, delete_bookmark, get_bookmarks};
use atrium_api::app::bsky::feed::{
    get_author_feed, get_feed, get_feed_generators, get_post_thread, get_posts, get_timeline,
    search_posts,
};
use atrium_api::app::bsky::graph::get_follows;
use atrium_api::app::bsky::notification::list_notifications;
use atrium_api::com::atproto::repo::{create_record, delete_record};
use atrium_api::com::atproto::server::get_session;
use atrium_api::types::string::Did;
use atrium_identity::did::CommonDidResolver;
use atrium_identity::handle::AtprotoHandleResolver;
use atrium_oauth::store::state::MemoryStateStore;
use atrium_oauth::{DefaultHttpClient, OAuthClient, OAuthSession};
use atrium_xrpc_client::reqwest::ReqwestClient;

use crate::session_store::KeychainSessionStore;

const BSKY_PUBLIC_SERVICE: &str = "https://bsky.social";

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
    pub async fn get_preferences(
        &self,
        params: get_preferences::Parameters,
    ) -> Result<get_preferences::OutputData, String> {
        viewer_call!(self, params, actor, get_preferences)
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
    pub async fn get_follows(
        &self,
        params: get_follows::Parameters,
    ) -> Result<get_follows::OutputData, String> {
        viewer_call!(self, params, graph, get_follows)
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
}
