#[cfg(debug_assertions)]
pub(crate) mod dev_login;
pub(crate) mod session_store;

use std::collections::{BTreeMap, HashMap};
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
use atrium_oauth::store::state::MemoryStateStore;
use atrium_oauth::{
    AtprotoClientMetadata, AuthMethod, AuthorizeOptions, CallbackOptions, CallbackParams,
    GrantType, KnownScope, OAuthClient, OAuthClientConfig, OAuthResolverConfig, Scope,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use url::Url;

use crate::atproto::viewer::{HttpClient, OAuth, ViewerAgent};
use crate::auth::session_store::KeychainSessionStore;
use crate::error::AppError;

const DOH_SERVICE_URL: &str = "https://cloudflare-dns.com/dns-query";
/// Bluesky entryway used as the authorization server for handle-less login.
const OAUTH_ENTRYWAY: &str = "https://bsky.social";
/// Portless loopback redirect URI embedded in the stable OAuth `client_id`.
///
/// The listener still binds an ephemeral port for the actual redirect. RFC
/// 8252 lets the authorization server accept any port when the registered
/// redirect URI omits one, while the authorization server binds refresh
/// tokens to the exact `client_id` they were issued to. Including an ephemeral
/// port in `client_id` would therefore break token refresh after every
/// restart with `invalid_grant`, surfacing as a DPoP `invalid_token` error.
const CLIENT_REDIRECT_URI: &str = "http://127.0.0.1/callback";

fn scopes() -> Vec<Scope> {
    vec![
        Scope::Known(KnownScope::Atproto),
        Scope::Known(KnownScope::TransitionGeneric),
        Scope::Known(KnownScope::TransitionChatBsky),
    ]
}

/// Stable loopback `client_id` shared across app launches.
fn loopback_client_id() -> String {
    let scope = scopes()
        .iter()
        .map(|scope| scope.as_ref())
        .collect::<Vec<_>>()
        .join(" ");
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("redirect_uri", CLIENT_REDIRECT_URI)
        .append_pair("scope", &scope)
        .finish();
    format!("http://localhost?{query}")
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
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub did: String,
    pub handle: String,
    pub display_name: Option<String>,
    pub avatar: Option<String>,
    pub description: Option<String>,
}

#[derive(Default)]
struct AuthState {
    active: Option<String>,
    sessions: HashMap<String, ViewerAgent>,
    accounts: BTreeMap<String, AccountSummary>,
}

/// Owns the `ATrium` OAuth client and the signed-in accounts.
pub struct AuthService {
    client: OAuth,
    redirect_uri: String,
    state: Mutex<AuthState>,
    refresh: Mutex<()>,
}

impl AuthService {
    /// Bind the loopback callback listener, create the `ATrium` OAuth client, and
    /// restore saved accounts from the OS keychain.
    #[expect(
        clippy::default_trait_access,
        reason = "resolver config types are private to atrium-oauth"
    )]
    pub async fn initialize(app: AppHandle) -> Result<Self, AppError> {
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
            client_metadata: AtprotoClientMetadata {
                client_id: loopback_client_id(),
                client_uri: None,
                redirect_uris: vec![redirect_uri.clone()],
                token_endpoint_auth_method: AuthMethod::None,
                grant_types: vec![GrantType::AuthorizationCode, GrantType::RefreshToken],
                scopes: scopes(),
                jwks_uri: None,
                token_endpoint_auth_signing_alg: None,
            },
            keys: None,
            resolver: OAuthResolverConfig {
                did_resolver,
                handle_resolver,
                authorization_server_metadata: Default::default(),
                protected_resource_metadata: Default::default(),
            },
            state_store: MemoryStateStore::default(),
            session_store: KeychainSessionStore::new(),
        })
        .map_err(|error| AppError::Init(error.to_string()))?;

        let service = Self {
            client,
            redirect_uri,
            state: Mutex::new(AuthState::default()),
            refresh: Mutex::new(()),
        };
        service.restore_saved_accounts().await;
        #[cfg(debug_assertions)]
        service.auto_login_dev_accounts().await;
        Ok(service)
    }

    /// Load the saved account directory and restore the last active OAuth
    /// account if one was remembered.
    async fn restore_saved_accounts(&self) {
        let directory = match KeychainSessionStore::load_directory().await {
            Ok(directory) => directory,
            Err(error) => {
                eprintln!("failed to read accounts from keychain: {error}");
                return;
            }
        };

        let mut summaries = BTreeMap::new();
        for (did, summary) in directory.accounts {
            if let Some(summary) = summary {
                summaries.insert(did, summary);
            }
        }

        let mut restored = None;
        if let Some(active_did) = directory.active.as_ref() {
            let fallback = summaries.get(active_did).cloned();
            match self.restore_oauth_account(active_did, fallback).await {
                Ok((agent, account)) => {
                    restored = Some((active_did.clone(), agent, account));
                }
                Err(error) => eprintln!("failed to restore OAuth session: {error}"),
            }
        }

        let mut state = self.state.lock().await;
        state.accounts.extend(summaries);
        if let Some((did, agent, account)) = restored {
            state.accounts.insert(did.clone(), account);
            state.sessions.insert(did.clone(), agent);
            state.active = Some(did);
        }
    }

    /// Rebuild the OAuth agent and profile for one saved account.
    async fn restore_oauth_account(
        &self,
        did: &str,
        fallback: Option<AccountSummary>,
    ) -> Result<(ViewerAgent, AccountSummary), AppError> {
        let did = Did::new(did.to_string()).map_err(|error| AppError::Init(error.to_string()))?;
        let session = self
            .client
            .restore(&did)
            .await
            .map_err(|error| AppError::Authorize(error.to_string()))?;
        let agent = ViewerAgent::OAuth(Arc::new(Agent::new(session)));
        let account = match fetch_profile(&agent).await {
            Ok(account) => {
                if let Err(error) = KeychainSessionStore::save_summary(&account).await {
                    eprintln!("failed to save account summary: {error}");
                }
                account
            }
            Err(error) => {
                eprintln!("failed to restore account profile: {error}");
                fallback.ok_or(error)?
            }
        };
        Ok((agent, account))
    }

    /// Start an authorization flow via the Bluesky entryway and return the URL
    /// to open in the browser. The entryway's own sign-in page collects the
    /// account handle, so no handle input is needed up front.
    pub async fn start(&self) -> Result<String, AppError> {
        self.client
            .authorize(
                OAUTH_ENTRYWAY,
                AuthorizeOptions {
                    redirect_uri: Some(self.redirect_uri.clone()),
                    scopes: scopes(),
                    ..Default::default()
                },
            )
            .await
            .map_err(|error| AppError::Authorize(error.to_string()))
    }

    /// Complete the flow using the callback received on the loopback listener.
    pub async fn complete(
        &self,
        payload: OAuthCallbackPayload,
    ) -> Result<AccountSummary, AppError> {
        if let Some(error) = payload.error {
            let detail = payload.error_description.unwrap_or(error);
            return Err(AppError::Callback(detail));
        }
        let code = payload.code.ok_or(AppError::IncompleteCallback)?;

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
            .map_err(|error| AppError::Callback(error.to_string()))?;

        let agent = ViewerAgent::OAuth(Arc::new(Agent::new(session)));
        let account = fetch_profile(&agent).await?;
        let did = account.did.clone();

        {
            let mut state = self.state.lock().await;
            state.sessions.insert(did.clone(), agent);
            state.accounts.insert(did.clone(), account.clone());
            state.active = Some(did.clone());
        }
        if let Err(error) = KeychainSessionStore::save_account(&account, Some(&did)).await {
            eprintln!("failed to save account: {error}");
        }
        Ok(account)
    }

    /// Validate the active session and refresh it if the token is expired.
    /// This calls `getSession` first so `ATrium` performs its guarded token
    /// refresh for both OAuth and app-password sessions, then re-fetches the
    /// profile.
    pub async fn refresh_session(&self) -> Result<AccountSummary, AppError> {
        // Intentionally held across the network refresh: this tokio mutex
        // serializes concurrent refresh commands so rotated tokens are not
        // written back out of order. The lock is async-aware, so waiting does
        // not block runtime threads.
        let _guard = self.refresh.lock().await;
        let (did, agent) = {
            let state = self.state.lock().await;
            let did = state.active.clone().ok_or(AppError::NotAuthenticated)?;
            let agent = state
                .sessions
                .get(&did)
                .cloned()
                .ok_or(AppError::NotAuthenticated)?;
            (did, agent)
        };
        agent
            .refresh_session()
            .await
            .map_err(AppError::SessionRefresh)?;
        let account = fetch_profile(&agent).await?;
        {
            let mut state = self.state.lock().await;
            state.accounts.insert(did, account.clone());
        }
        if matches!(agent, ViewerAgent::OAuth(_))
            && let Err(error) = KeychainSessionStore::save_summary(&account).await
        {
            eprintln!("failed to save account summary: {error}");
        }
        Ok(account)
    }

    pub async fn current_account(&self) -> Option<AccountSummary> {
        let state = self.state.lock().await;
        state
            .active
            .as_ref()
            .and_then(|did| state.accounts.get(did).cloned())
    }

    /// All accounts known in this run: saved OAuth accounts plus app-password
    /// accounts added for verification.
    pub async fn accounts(&self) -> Vec<AccountSummary> {
        self.state.lock().await.accounts.values().cloned().collect()
    }

    /// Switch the active account, restoring a saved OAuth session on demand.
    pub async fn switch_account(&self, did: String) -> Result<AccountSummary, AppError> {
        let (loaded, known) = {
            let state = self.state.lock().await;
            (
                state.sessions.get(&did).cloned(),
                state.accounts.get(&did).cloned(),
            )
        };

        if let Some(agent) = loaded {
            let summary = known.ok_or(AppError::AccountNotFound)?;
            {
                let mut state = self.state.lock().await;
                state.active = Some(did.clone());
            }
            let persistent = matches!(agent, ViewerAgent::OAuth(_));
            let active = if persistent { Some(did.as_str()) } else { None };
            if let Err(error) = KeychainSessionStore::set_active(active).await {
                eprintln!("failed to remember active account: {error}");
            }
            return Ok(summary);
        }

        let Some(fallback) = known else {
            return Err(AppError::AccountNotFound);
        };
        match self.restore_oauth_account(&did, Some(fallback)).await {
            Ok((agent, summary)) => {
                {
                    let mut state = self.state.lock().await;
                    state.sessions.insert(did.clone(), agent);
                    state.accounts.insert(did.clone(), summary.clone());
                    state.active = Some(did.clone());
                }
                if let Err(error) = KeychainSessionStore::set_active(Some(&did)).await {
                    eprintln!("failed to remember active account: {error}");
                }
                Ok(summary)
            }
            Err(error) => {
                eprintln!("failed to switch account: {error}");
                Err(AppError::AccountNotFound)
            }
        }
    }

    /// Whether the active session uses OAuth or an app-password token.
    pub async fn active_auth_kind(&self) -> Option<&'static str> {
        let state = self.state.lock().await;
        let did = state.active.as_ref()?;
        state.sessions.get(did).map(|agent| match agent {
            ViewerAgent::OAuth(_) => "oauth",
            ViewerAgent::Password { .. } => "password",
        })
    }

    /// Return the authenticated agent, or `NotAuthenticated` when signed out.
    pub(crate) async fn viewer_agent(&self) -> Result<ViewerAgent, AppError> {
        let state = self.state.lock().await;
        let did = state.active.as_ref().ok_or(AppError::NotAuthenticated)?;
        state
            .sessions
            .get(did)
            .cloned()
            .ok_or(AppError::NotAuthenticated)
    }

    /// Add an app-password session to memory, optionally making it active.
    async fn add_password_account(
        &self,
        identifier: &str,
        password: &str,
        make_active: bool,
    ) -> Result<AccountSummary, AppError> {
        let identifier = identifier.trim();
        if identifier.is_empty() || password.is_empty() {
            return Err(AppError::PasswordLogin(
                "handle/DID and app password are required".into(),
            ));
        }
        let agent = ViewerAgent::login_with_password(identifier, password)
            .await
            .map_err(AppError::PasswordLogin)?;
        let account = fetch_profile(&agent).await?;
        let did = account.did.clone();
        {
            let mut state = self.state.lock().await;
            state.sessions.insert(did.clone(), agent);
            state.accounts.insert(did.clone(), account.clone());
            if make_active {
                state.active = Some(did);
            }
        }
        Ok(account)
    }

    /// Debug builds (`pnpm tauri dev`) sign in every account configured in
    /// `.env` so manual QA does not start with repeated password logins. The
    /// first account becomes active; failures are counted without logging
    /// handles or credentials.
    #[cfg(debug_assertions)]
    async fn auto_login_dev_accounts(&self) {
        let accounts = crate::auth::dev_login::load_dev_accounts();
        if accounts.is_empty() {
            return;
        }
        let mut signed_in = 0usize;
        let mut failed = 0usize;
        let mut make_active = true;
        for credentials in accounts {
            match self
                .add_password_account(&credentials.identifier, &credentials.password, make_active)
                .await
            {
                Ok(_) => {
                    signed_in += 1;
                    make_active = false;
                }
                Err(_) => failed += 1,
            }
        }
        eprintln!(".env auto-login: {signed_in} account(s) signed in, {failed} failed");
    }

    /// Sign in with a handle/DID and an app password for manual testing.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::PasswordLogin`] when the credentials are rejected.
    pub async fn sign_in_with_password(
        &self,
        identifier: &str,
        password: &str,
    ) -> Result<AccountSummary, AppError> {
        let account = self
            .add_password_account(identifier, password, true)
            .await?;
        // App-password sessions are memory-only; do not restore them on launch.
        if let Err(error) = KeychainSessionStore::set_active(None).await {
            eprintln!("failed to clear active account: {error}");
        }
        Ok(account)
    }

    /// Sign out of the active account without removing it, so it can be
    /// switched back to from the account list.
    pub async fn sign_out(&self) -> Result<(), AppError> {
        let had_active = {
            let mut state = self.state.lock().await;
            state.active.take().is_some()
        };
        if had_active && let Err(error) = KeychainSessionStore::set_active(None).await {
            eprintln!("failed to clear active account: {error}");
        }
        Ok(())
    }

    /// Remove one account from memory and (for OAuth) from the keychain and
    /// revoke its server session when possible.
    pub async fn remove_account(&self, did: &str) -> Result<(), AppError> {
        let (agent, known) = {
            let mut state = self.state.lock().await;
            if state.active.as_deref() == Some(did) {
                state.active = None;
            }
            let agent = state.sessions.remove(did);
            let known = state.accounts.remove(did).is_some();
            (agent, known)
        };
        if !known && agent.is_none() {
            return Ok(());
        }

        let is_password = matches!(agent, Some(ViewerAgent::Password { .. }));
        if is_password {
            // App-password sessions are memory-only; dropping the agent logs out.
            return Ok(());
        }

        if let Ok(did) = Did::new(did.to_string()) {
            let _ = self.client.revoke(&did).await;
        }
        if let Err(error) = KeychainSessionStore::remove_account(did).await {
            eprintln!("failed to remove account from keychain: {error}");
        }
        Ok(())
    }
}

async fn fetch_profile(agent: &ViewerAgent) -> Result<AccountSummary, AppError> {
    let did = agent.did().await.ok_or(AppError::NotAuthenticated)?;
    let params = GetProfileParameters {
        actor: did.clone().into(),
    };
    let profile = agent
        .get_profile(params.into())
        .await
        .map_err(AppError::Profile)?;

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

fn callback_language(accept_language: &str) -> &'static str {
    let tag = accept_language
        .split(',')
        .next()
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    for locale in ["ja", "de", "es", "fr", "ko", "pt"] {
        if tag == locale || tag.starts_with(&format!("{locale}-")) {
            return locale;
        }
    }
    "en"
}

fn callback_message(succeeded: bool, locale: &str) -> &'static str {
    match (succeeded, locale) {
        (true, "ja") => {
            "認証が完了しました。このウィンドウを閉じて Urara Desktop に戻ってください。"
        }
        (false, "ja") => {
            "認証を完了できませんでした。このウィンドウを閉じて Urara Desktop に戻り、もう一度お試しください。"
        }
        (true, "de") => {
            "Authentifizierung abgeschlossen. Schließe dieses Fenster und kehre zu Urara Desktop zurück."
        }
        (false, "de") => {
            "Authentifizierung konnte nicht abgeschlossen werden. Schließe dieses Fenster, kehre zu Urara Desktop zurück und versuche es erneut."
        }
        (true, "es") => "Autenticación completada. Cierra esta ventana y vuelve a Urara Desktop.",
        (false, "es") => {
            "No se pudo completar la autenticación. Cierra esta ventana, vuelve a Urara Desktop e inténtalo de nuevo."
        }
        (true, "fr") => {
            "Authentification terminée. Fermez cette fenêtre et revenez à Urara Desktop."
        }
        (false, "fr") => {
            "Impossible de terminer l'authentification. Fermez cette fenêtre, revenez à Urara Desktop et réessayez."
        }
        (true, "ko") => "인증이 완료되었습니다. 이 창을 닫고 Urara Desktop으로 돌아가세요.",
        (false, "ko") => {
            "인증을 완료하지 못했습니다. 이 창을 닫고 Urara Desktop으로 돌아가 다시 시도하세요."
        }
        (true, "pt") => "Autenticação concluída. Feche esta janela e volte para o Urara Desktop.",
        (false, "pt") => {
            "Não foi possível concluir a autenticação. Feche esta janela, volte para o Urara Desktop e tente novamente."
        }
        (true, _) => "Authentication complete. Close this window and return to Urara Desktop.",
        (false, _) => {
            "Could not complete authentication. Close this window, return to Urara Desktop, and try again."
        }
    }
}

fn callback_page(succeeded: bool, accept_language: &str) -> String {
    let locale = callback_language(accept_language);
    let message = callback_message(succeeded, locale);
    format!(
        "<!doctype html><html lang=\"{locale}\"><head><meta charset=\"utf-8\"><title>Urara</title><style>body{{font-family:'Geist Variable','Noto Sans JP Variable',-apple-system,BlinkMacSystemFont,'Hiragino Sans',sans-serif;background:#f3f0ea;color:#24211c;display:grid;place-items:center;height:100vh;margin:0}}main{{max-width:420px;text-align:center;padding:32px}}h1{{font-weight:600;font-size:28px;margin:0 0 12px}}p{{color:#7c7468;line-height:1.8;margin:0}}</style></head><body><main><h1>Urara</h1><p>{message}</p></main></body></html>"
    )
}

fn header_value<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

fn respond(mut stream: std::net::TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

/// Bind a loopback listener on an ephemeral port and keep serving authorization
/// callbacks for the lifetime of the application. The port is not part of the
/// OAuth `client_id` (see [`CLIENT_REDIRECT_URI`]), so the client identity is
/// stable across launches even though the port changes.
fn spawn_loopback_listener(app: AppHandle) -> Result<(u16, String), AppError> {
    let listener =
        TcpListener::bind(("127.0.0.1", 0)).map_err(|error| AppError::Init(error.to_string()))?;
    let port = listener
        .local_addr()
        .map_err(|error| AppError::Init(error.to_string()))?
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

            let accept_language = header_value(&request, "accept-language").unwrap_or("");
            let succeeded = callback.error.is_none() && callback.code.is_some();
            respond(stream, "200 OK", &callback_page(succeeded, accept_language));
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

    mod callback_page {
        use super::*;

        #[test]
        fn selects_locale_from_accept_language() {
            assert_eq!(callback_language("ja-JP,ja;q=0.9,en;q=0.8"), "ja");
            assert_eq!(callback_language("pt-BR,pt;q=0.9"), "pt");
        }

        #[test]
        fn falls_back_to_english() {
            assert_eq!(callback_language("nl-NL,nl;q=0.9"), "en");
            assert!(callback_page(true, "en").contains("lang=\"en\""));
        }
    }

    mod loopback_client_id {
        use super::*;

        #[test]
        fn is_stable_and_omits_the_listener_port() {
            let expected = "http://localhost?redirect_uri=http%3A%2F%2F127.0.0.1%2Fcallback&scope=atproto+transition%3Ageneric+transition%3Achat.bsky";
            assert_eq!(loopback_client_id(), expected);
        }
    }
}
