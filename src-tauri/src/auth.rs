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
    AtprotoLocalhostClientMetadata, AuthorizeOptions, CallbackOptions, CallbackParams, KnownScope,
    OAuthClient, OAuthClientConfig, OAuthResolverConfig, Scope,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;
use url::Url;

use crate::error::AppError;
use crate::session_store::KeychainSessionStore;
use crate::viewer::{HttpClient, OAuth, ViewerAgent};

const DOH_SERVICE_URL: &str = "https://cloudflare-dns.com/dns-query";
/// Bluesky entryway used as the authorization server for handle-less login.
const OAUTH_ENTRYWAY: &str = "https://bsky.social";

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

/// Owns the `ATrium` OAuth client and the currently signed-in agent.
pub struct AuthService {
    client: OAuth,
    redirect_uri: String,
    agent: Mutex<Option<ViewerAgent>>,
    account: Mutex<Option<AccountSummary>>,
}

impl AuthService {
    /// Bind the loopback callback listener, create the `ATrium` OAuth client, and
    /// restore any session saved in the OS keychain.
    #[allow(clippy::default_trait_access)] // resolver config types are private to atrium-oauth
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
            session_store: KeychainSessionStore::new(),
        })
        .map_err(|error| AppError::Init(error.to_string()))?;

        let service = Self {
            client,
            redirect_uri,
            agent: Mutex::new(None),
            account: Mutex::new(None),
        };
        service.restore().await;
        Ok(service)
    }

    /// Restore the saved OAuth session and account profile if one exists.
    async fn restore(&self) {
        let stored = match KeychainSessionStore::load_latest().await {
            Ok(stored) => stored,
            Err(error) => {
                eprintln!("failed to read session from keychain: {error}");
                return;
            }
        };
        let Some((did, _)) = stored else {
            return;
        };
        let did = match Did::new(did) {
            Ok(did) => did,
            Err(error) => {
                eprintln!("invalid stored DID: {error}");
                return;
            }
        };
        let session = match self.client.restore(&did).await {
            Ok(session) => session,
            Err(error) => {
                eprintln!("failed to restore OAuth session: {error}");
                return;
            }
        };
        let agent = ViewerAgent::OAuth(Arc::new(Agent::new(session)));
        *self.agent.lock().await = Some(agent.clone());
        match fetch_profile(&agent).await {
            Ok(account) => *self.account.lock().await = Some(account),
            Err(error) => eprintln!("failed to restore account profile: {error}"),
        }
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

        *self.agent.lock().await = Some(agent);
        *self.account.lock().await = Some(account.clone());
        Ok(account)
    }

    /// Re-fetch the signed-in profile. Any expired access token is refreshed by
    /// `ATrium`'s `OAuthSession` automatically during the request.
    pub async fn refresh_profile(&self) -> Result<AccountSummary, AppError> {
        let agent = self
            .agent
            .lock()
            .await
            .clone()
            .ok_or(AppError::NotAuthenticated)?;
        let account = fetch_profile(&agent).await?;
        *self.account.lock().await = Some(account.clone());
        Ok(account)
    }

    pub async fn current_account(&self) -> Option<AccountSummary> {
        self.account.lock().await.clone()
    }

    /// Return the authenticated agent, or `NotAuthenticated` when signed out.
    pub(crate) async fn viewer_agent(&self) -> Result<ViewerAgent, AppError> {
        self.agent
            .lock()
            .await
            .clone()
            .ok_or(AppError::NotAuthenticated)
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
        *self.agent.lock().await = Some(agent);
        *self.account.lock().await = Some(account.clone());
        Ok(account)
    }

    /// Revoke the active session and clear both in-memory and keychain state.
    pub async fn sign_out(&self) -> Result<(), AppError> {
        let account = self.account.lock().await.take();
        let agent = self.agent.lock().await.take();

        let Some(account) = account else {
            return Ok(());
        };
        if !matches!(agent, Some(ViewerAgent::OAuth(_))) {
            // App-password sessions are memory-only; dropping the agent logs out.
            return Ok(());
        }
        let did = Did::new(account.did).map_err(|error| AppError::Revoke(error.to_string()))?;
        let revoke_result = self.client.revoke(&did).await;
        // Always clear local credentials, even if the server-side revoke fails.
        if let Err(error) = KeychainSessionStore::new().clear_stored().await {
            eprintln!("failed to clear session from keychain: {error}");
        }
        revoke_result.map_err(|error| AppError::Revoke(error.to_string()))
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

/// Bind a temporary loopback listener on an ephemeral port and keep serving
/// authorization callbacks for the lifetime of the application.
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
}
