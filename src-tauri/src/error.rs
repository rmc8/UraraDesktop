use serde::{Serialize, Serializer};
use thiserror::Error;

/// Errors surfaced by the authentication layer and Tauri commands.
///
/// `code` is a stable identifier localized by the frontend; `detail` is
/// non-localized technical context from the underlying library or server.
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Failed to initialize authentication: {0}")]
    Init(String),
    #[error("Handle or DID is empty")]
    EmptyHandle,
    #[error("Failed to start OAuth: {0}")]
    Authorize(String),
    #[error("OAuth callback is incomplete")]
    IncompleteCallback,
    #[error("Failed to complete OAuth: {0}")]
    Callback(String),
    #[error("Not signed in")]
    NotAuthenticated,
    #[error("OAuth has not been started")]
    OAuthNotStarted,
    #[error("Failed to fetch profile: {0}")]
    Profile(String),
    #[error("Failed to clear session: {0}")]
    Revoke(String),
}

impl AuthError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Init(_) => "init",
            Self::EmptyHandle => "emptyHandle",
            Self::Authorize(_) => "authorize",
            Self::IncompleteCallback => "incompleteCallback",
            Self::Callback(_) => "callback",
            Self::NotAuthenticated => "notAuthenticated",
            Self::OAuthNotStarted => "notStarted",
            Self::Profile(_) => "profile",
            Self::Revoke(_) => "revoke",
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Init(detail)
            | Self::Authorize(detail)
            | Self::Callback(detail)
            | Self::Profile(detail)
            | Self::Revoke(detail) => Some(detail),
            Self::EmptyHandle
            | Self::IncompleteCallback
            | Self::NotAuthenticated
            | Self::OAuthNotStarted => None,
        }
    }
}

#[derive(Serialize)]
struct AuthErrorPayload<'a> {
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'a str>,
}

impl Serialize for AuthError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        AuthErrorPayload {
            code: self.code(),
            detail: self.detail(),
        }
        .serialize(serializer)
    }
}
