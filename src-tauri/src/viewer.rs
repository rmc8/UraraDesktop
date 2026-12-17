use std::sync::Arc;

use atrium_api::agent::Agent;
use atrium_api::agent::atp_agent::{CredentialSession, store::MemorySessionStore};
use atrium_api::app::bsky::actor::get_profile;
use atrium_api::app::bsky::feed::{get_feed, get_posts, get_timeline};
use atrium_api::app::bsky::graph::get_follows;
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
    Password(Arc<PasswordAgent>),
}

macro_rules! viewer_call {
    ($self:expr, $params:expr, $module:ident, $method:ident) => {{
        let result = match $self {
            ViewerAgent::OAuth(agent) => agent.api.app.bsky.$module.$method($params).await,
            ViewerAgent::Password(agent) => agent.api.app.bsky.$module.$method($params).await,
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
        let session = CredentialSession::new(
            ReqwestClient::new(BSKY_PUBLIC_SERVICE),
            MemorySessionStore::default(),
        );
        session
            .login(identifier, password)
            .await
            .map_err(|error| error.to_string())?;
        Ok(Self::Password(Arc::new(Agent::new(session))))
    }

    pub async fn did(&self) -> Option<Did> {
        match self {
            Self::OAuth(agent) => agent.did().await,
            Self::Password(agent) => agent.did().await,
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
            Self::Password(agent) => agent.api.app.bsky.actor.get_profile(params).await,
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
    pub async fn get_follows(
        &self,
        params: get_follows::Parameters,
    ) -> Result<get_follows::OutputData, String> {
        viewer_call!(self, params, graph, get_follows)
    }
}
