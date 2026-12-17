mod auth;
mod error;
mod session_store;
mod stream;
mod timeline;
mod viewer;

use std::sync::Arc;

use auth::{AccountSummary, AuthService, OAuthCallbackPayload};
use error::AppError;
use stream::StreamControl;
use tauri::State;
use timeline::{TimelineFeed, TimelinePage};
use tokio::sync::{Mutex, OnceCell};

#[derive(Default)]
struct AppState {
    auth: OnceCell<Arc<AuthService>>,
    stream: Mutex<Option<StreamControl>>,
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
    service.complete(callback).await
}

#[tauri::command]
async fn oauth_refresh_profile(state: State<'_, AppState>) -> Result<AccountSummary, AppError> {
    let service = state.auth.get().ok_or(AppError::NotAuthenticated)?;
    service.refresh_profile().await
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            oauth_start,
            password_login,
            oauth_complete,
            oauth_refresh_profile,
            oauth_current_account,
            oauth_logout,
            get_timeline,
            start_following_stream,
            stop_following_stream
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("Urara Desktop failed to start: {error}");
        std::process::exit(1);
    }
}
