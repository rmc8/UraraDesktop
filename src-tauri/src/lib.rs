mod auth;
mod error;

use std::sync::Arc;

use auth::{AccountSummary, AuthService, OAuthCallbackPayload};
use error::AuthError;
use tauri::State;
use tokio::sync::OnceCell;

#[derive(Default)]
struct AppState {
    auth: OnceCell<Arc<AuthService>>,
}

async fn auth_service(
    app: tauri::AppHandle,
    state: &State<'_, AppState>,
) -> Result<Arc<AuthService>, AuthError> {
    state
        .auth
        .get_or_try_init(|| async { AuthService::initialize(app).map(Arc::new) })
        .await
        .cloned()
}

#[tauri::command]
async fn oauth_start(
    handle: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, AuthError> {
    let service = auth_service(app, &state).await?;
    service.start(&handle).await
}

#[tauri::command]
async fn oauth_complete(
    callback: OAuthCallbackPayload,
    state: State<'_, AppState>,
) -> Result<AccountSummary, AuthError> {
    let service = state
        .auth
        .get()
        .ok_or_else(|| AuthError::Init("OAuth が開始されていません".to_string()))?;
    service.complete(callback).await
}

#[tauri::command]
async fn oauth_refresh_profile(state: State<'_, AppState>) -> Result<AccountSummary, AuthError> {
    let service = state.auth.get().ok_or(AuthError::NotAuthenticated)?;
    service.refresh_profile().await
}

#[tauri::command]
async fn oauth_current_account(
    state: State<'_, AppState>,
) -> Result<Option<AccountSummary>, AuthError> {
    let Some(service) = state.auth.get() else {
        return Ok(None);
    };
    Ok(service.current_account().await)
}

#[tauri::command]
async fn oauth_logout(state: State<'_, AppState>) -> Result<(), AuthError> {
    let Some(service) = state.auth.get() else {
        return Ok(());
    };
    service.sign_out().await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            oauth_start,
            oauth_complete,
            oauth_refresh_profile,
            oauth_current_account,
            oauth_logout
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Urara Desktop failed to start: {error}");
        std::process::exit(1);
    }
}
