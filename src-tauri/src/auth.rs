use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use atrium_api::agent::Agent;
use atrium_api::app::bsky::actor::get_profile::ParametersData as GetProfileParameters;
use atrium_api::types::string::Did;
use atrium_identity::did::{CommonDidResolver, CommonDidResolverConfig, DEFAULT_PLC_DIRECTORY_URL};
use atrium_identity::handle::{
    AtprotoHandleResolver, AtprotoHandleResolverConfig, DohDnsTxtResolver, DohDnsTxtResolverConfig,
};
use atrium_oauth::store::session::MemorySessionStore;
use atrium_oauth::store::state::MemoryStateStore;
use atrium_oauth::{
    AtprotoLocalhostClientMetadata, AuthorizeOptions, CallbackOptions, CallbackParams,
    DefaultHttpClient, KnownScope, OAuthClient, OAuthClientConfig, OAuthResolverConfig,
    OAuthSession, Scope,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use url::Url;

use crate::error::AuthError;

const DOH_SERVICE_URL: &str = "https://cloudflare-dns.com/dns-query";

type HttpClient = DefaultHttpClient;
type DidResolver = CommonDidResolver<HttpClient>;
type HandleResolver = AtprotoHandleResolver<DohDnsTxtResolver<HttpClient>, HttpClient>;
type OAuth = OAuthClient<MemoryStateStore, MemorySessionStore, DidResolver, HandleResolver>;
type Session = OAuthSession<HttpClient, DidResolver, HandleResolver, MemorySessionStore>;
type ViewerAgent = Agent<Session>;

fn scopes() -> Vec<Scope> {
    vec![
        Scope::Known(KnownScope::Atproto),
        Scope::Known(KnownScope::TransitionGeneric),
        Scope::Known(KnownScope::TransitionChatBsky),
    ]
}

/// Callback payload forwarded to the frontend when the loopback server receives
/// the authorization response.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthCallbackPayload {
    pub code: Option<String>,
    pub state: Option<String>,
    pub iss: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

/// Account summary exposed to the frontend.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub did: String,
    pub handle: String,
    pub display_name: Option<String>,
    pub avatar: Option<String>,
    pub description: Option<String>,
}

/// Owns the ATrium OAuth client and the currently signed-in agent.
pub struct AuthService {
    client: OAuth,
    redirect_uri: String,
    agent: Mutex<Option<Arc<ViewerAgent>>>,
    account: Mutex<Option<AccountSummary>>,
}

impl AuthService {
    /// Bind the loopback callback listener and create the ATrium OAuth client.
    pub fn initialize(app: AppHandle) -> Result<Self, AuthError> {
        let (_, redirect_uri) = spawn_loopback_listener(app)?;

        let http_client = Arc::new(HttpClient::default());
        let did_resolver = CommonDidResolver::new(CommonDidResolverConfig {
            plc_directory_url: DEFAULT_PLC_DIRECTORY_URL.to_string(),
            http_client: Arc::clone(&http_client),
        });
        let dns_txt_resolver = DohDnsTxtResolver::new(DohDnsTxtResolverConfig {
            service_url: DOH_SERVICE_URL.to_string(),
            http_client: Arc::clone(&http_client),
        });
        let handle_resolver = AtprotoHandleResolver::new(AtprotoHandleResolverConfig {
            dns_txt_resolver,
            http_client: Arc::clone(&http_client),
        });

        let client = OAuthClient::new(OAuthClientConfig {
            client_metadata: AtprotoLocalhostClientMetadata {
                redirect_uris: Some(vec![redirect_uri.clone()]),
                scopes: Some(scopes()),
            },
            keys: None,
            resolver: OAuthResolverConfig {
                did_resolver,
                handle_resolver,
                authorization_server_metadata: Default::default(),
                protected_resource_metadata: Default::default(),
            },
            state_store: MemoryStateStore::default(),
            session_store: MemorySessionStore::default(),
        })
        .map_err(|error| AuthError::Init(error.to_string()))?;

        Ok(Self {
            client,
            redirect_uri,
            agent: Mutex::new(None),
            account: Mutex::new(None),
        })
    }

    /// Start an authorization flow and return the URL to open in the browser.
    pub async fn start(&self, handle: &str) -> Result<String, AuthError> {
        let handle = handle.trim().trim_start_matches('@');
        if handle.is_empty() {
            return Err(AuthError::EmptyHandle);
        }

        self.client
            .authorize(
                handle,
                AuthorizeOptions {
                    redirect_uri: Some(self.redirect_uri.clone()),
                    scopes: scopes(),
                    ..Default::default()
                },
            )
            .await
            .map_err(|error| AuthError::Authorize(error.to_string()))
    }

    /// Complete the flow using the callback received on the loopback listener.
    pub async fn complete(
        &self,
        payload: OAuthCallbackPayload,
    ) -> Result<AccountSummary, AuthError> {
        if let Some(error) = payload.error {
            let detail = payload.error_description.unwrap_or(error);
            return Err(AuthError::Callback(detail));
        }
        let code = payload.code.ok_or(AuthError::IncompleteCallback)?;

        let (session, _) = self
            .client
            .callback(
                CallbackParams {
                    code,
                    state: payload.state,
                    iss: payload.iss,
                },
                CallbackOptions {
                    redirect_uri: Some(self.redirect_uri.clone()),
                },
            )
            .await
            .map_err(|error| AuthError::Callback(error.to_string()))?;

        let agent = Arc::new(Agent::new(session));
        let account = fetch_profile(&agent).await?;

        *self.agent.lock().await = Some(Arc::clone(&agent));
        *self.account.lock().await = Some(account.clone());
        Ok(account)
    }

    /// Re-fetch the signed-in profile. Any expired access token is refreshed by
    /// ATrium's `OAuthSession` automatically during the request.
    pub async fn refresh_profile(&self) -> Result<AccountSummary, AuthError> {
        let agent = self
            .agent
            .lock()
            .await
            .clone()
            .ok_or(AuthError::NotAuthenticated)?;
        let account = fetch_profile(&agent).await?;
        *self.account.lock().await = Some(account.clone());
        Ok(account)
    }

    pub async fn current_account(&self) -> Option<AccountSummary> {
        self.account.lock().await.clone()
    }

    /// Revoke the active session and clear the in-memory agent.
    pub async fn sign_out(&self) -> Result<(), AuthError> {
        let account = self.account.lock().await.take();
        *self.agent.lock().await = None;

        let Some(account) = account else {
            return Ok(());
        };
        let did = Did::new(account.did).map_err(|error| AuthError::Revoke(error.to_string()))?;
        self.client
            .revoke(&did)
            .await
            .map_err(|error| AuthError::Revoke(error.to_string()))
    }
}

async fn fetch_profile(agent: &ViewerAgent) -> Result<AccountSummary, AuthError> {
    let did = agent.did().await.ok_or(AuthError::NotAuthenticated)?;
    let params = GetProfileParameters {
        actor: did.clone().into(),
    };
    let profile = agent
        .api
        .app
        .bsky
        .actor
        .get_profile(params.into())
        .await
        .map_err(|error| AuthError::Profile(error.to_string()))?;

    Ok(AccountSummary {
        did: profile.did.as_ref().to_string(),
        handle: profile.handle.as_ref().to_string(),
        display_name: profile.display_name.clone(),
        avatar: profile.avatar.clone(),
        description: profile.description.clone(),
    })
}

/// Parse the request target from the loopback callback request. Kept separate
/// from the socket code so it can be covered by unit tests.
fn parse_callback_request(request: &str) -> Option<OAuthCallbackPayload> {
    let request_line = request.lines().next()?;
    let target = request_line.split_whitespace().nth(1)?;
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != "/callback" {
        return None;
    }

    let param = |name: &str| {
        url.query_pairs()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.into_owned())
    };

    Some(OAuthCallbackPayload {
        code: param("code"),
        state: param("state"),
        iss: param("iss"),
        error: param("error"),
        error_description: param("error_description"),
    })
}

fn callback_page(succeeded: bool) -> &'static str {
    if succeeded {
        "<!doctype html><html lang=\"ja\"><head><meta charset=\"utf-8\"><title>Urara</title><style>body{font-family:-apple-system,BlinkMacSystemFont,'Hiragino Sans',sans-serif;background:#f3f0ea;color:#24211c;display:grid;place-items:center;height:100vh;margin:0}main{max-width:420px;text-align:center;padding:32px}h1{font-family:'Iowan Old Style',Georgia,serif;font-weight:400;font-size:28px;margin:0 0 12px}p{color:#7c7468;line-height:1.8;margin:0}</style></head><body><main><h1>Urara</h1><p>認証が完了しました。このウィンドウを閉じて Urara Desktop に戻ってください。</p></main></body></html>"
    } else {
        "<!doctype html><html lang=\"ja\"><head><meta charset=\"utf-8\"><title>Urara</title><style>body{font-family:-apple-system,BlinkMacSystemFont,'Hiragino Sans',sans-serif;background:#f3f0ea;color:#24211c;display:grid;place-items:center;height:100vh;margin:0}main{max-width:420px;text-align:center;padding:32px}h1{font-family:'Iowan Old Style',Georgia,serif;font-weight:400;font-size:28px;margin:0 0 12px}p{color:#7c7468;line-height:1.8;margin:0}</style></head><body><main><h1>Urara</h1><p>認証を完了できませんでした。このウィンドウを閉じて Urara Desktop に戻り、もう一度お試しください。</p></main></body></html>"
    }
}

fn respond(mut stream: std::net::TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

/// Bind a temporary loopback listener on an ephemeral port and keep serving
/// authorization callbacks for the lifetime of the application.
fn spawn_loopback_listener(app: AppHandle) -> Result<(u16, String), AuthError> {
    let listener =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|error| AuthError::Init(error.to_string()))?;
    let port = listener
        .local_addr()
        .map_err(|error| AuthError::Init(error.to_string()))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");

    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else {
                continue;
            };
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .ok();
            let mut buffer = [0u8; 8192];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]);

            let Some(callback) = parse_callback_request(&request) else {
                respond(stream, "404 Not Found", "Not Found");
                continue;
            };

            let succeeded = callback.error.is_none() && callback.code.is_some();
            respond(stream, "200 OK", callback_page(succeeded));
            let _ = app.emit("oauth-callback", callback);
        }
    });

    Ok((port, redirect_uri))
}

#[cfg(test)]
mod tests {
    use super::*;

    mod parse_callback_request {
        use super::*;

        #[test]
        fn extracts_code_state_and_issuer_from_callback() {
            let request = "GET /callback?code=abc&state=xyz&iss=https%3A%2F%2Fbsky.social HTTP/1.1\r\nHost: 127.0.0.1\r\n";

            let parsed = parse_callback_request(request);

            let callback =
                parsed.unwrap_or_else(|| panic!("callback should parse for request: {request}"));
            assert_eq!(callback.code.as_deref(), Some("abc"));
            assert_eq!(callback.state.as_deref(), Some("xyz"));
            assert_eq!(callback.iss.as_deref(), Some("https://bsky.social"));
        }

        #[test]
        fn returns_none_for_non_callback_path() {
            let request = "GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1\r\n";

            assert!(parse_callback_request(request).is_none());
        }

        #[test]
        fn extracts_error_description_when_authorization_fails() {
            let request = "GET /callback?error=access_denied&error_description=User%20cancelled HTTP/1.1\r\nHost: 127.0.0.1\r\n";

            let parsed = parse_callback_request(request);

            let callback =
                parsed.unwrap_or_else(|| panic!("callback should parse for request: {request}"));
            assert_eq!(callback.error.as_deref(), Some("access_denied"));
            assert_eq!(
                callback.error_description.as_deref(),
                Some("User cancelled")
            );
        }
    }
}
