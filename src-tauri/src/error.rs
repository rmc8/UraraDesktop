use serde::{Serialize, Serializer};
use thiserror::Error;

/// Errors surfaced by Tauri commands.
///
/// `code` is a stable identifier localized by the frontend; `detail` is
/// non-localized technical context from the underlying library or server.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Failed to initialize authentication: {0}")]
    Init(String),
    #[error("Failed to start OAuth: {0}")]
    Authorize(String),
    #[error("Failed to sign in with an app password: {0}")]
    PasswordLogin(String),
    #[error("OAuth callback is incomplete")]
    IncompleteCallback,
    #[error("Failed to complete OAuth: {0}")]
    Callback(String),
    #[error("Not signed in")]
    NotAuthenticated,
    #[error("OAuth has not been started")]
    OAuthNotStarted,
    #[error("Account not available")]
    AccountNotFound,
    #[error("Failed to fetch profile: {0}")]
    Profile(String),
    #[error("Failed to refresh session: {0}")]
    SessionRefresh(String),
    #[error("Failed to load timeline: {0}")]
    Timeline(String),
    #[error("Failed to load notifications: {0}")]
    Notifications(String),
    #[error("Search failed: {0}")]
    Search(String),
    #[error("Failed to load thread: {0}")]
    Thread(String),
    #[error("Failed to update post: {0}")]
    PostAction(String),
    #[error("Failed to publish post: {0}")]
    Compose(String),
    #[error("Failed to load follow list: {0}")]
    Follows(String),
    #[error("Failed to update follow: {0}")]
    Follow(String),
    #[error("Moderation failed: {0}")]
    Moderation(String),
    #[error("Failed to update Standard.site reaction: {0}")]
    StandardSite(String),
    #[error("Poll request failed: {0}")]
    Poll(String),
    #[error("Settings request failed: {0}")]
    Settings(String),
    #[error("Chat request failed: {0}")]
    Chat(String),
    #[error("Chat recipient only accepts messages from followed accounts: {0}")]
    ChatNotFollowedBySender(String),
    #[error("Chat recipient has messages disabled: {0}")]
    ChatMessagesDisabled(String),
    #[error("Chat recipient is blocked by the sender: {0}")]
    ChatBlockedActor(String),
    #[error("Chat sender is blocked by the recipient: {0}")]
    ChatBlockedSubject(String),
    #[error("Chat recipient was not found: {0}")]
    ChatRecipientNotFound(String),
    #[error("Chat account is suspended: {0}")]
    ChatAccountSuspended(String),
    #[error("Chat group owner must lock the group before leaving: {0}")]
    ChatOwnerCannotLeave(String),
    #[error("Chat action requires the group owner: {0}")]
    ChatInsufficientRole(String),
    #[error("Chat conversation is locked: {0}")]
    ChatConvoLocked(String),
    #[error("Translation failed: {0}")]
    Translate(String),
    #[error("Desktop notification failed: {0}")]
    Notification(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Init(_) => "init",
            Self::Authorize(_) => "authorize",
            Self::PasswordLogin(_) => "passwordLogin",
            Self::IncompleteCallback => "incompleteCallback",
            Self::Callback(_) => "callback",
            Self::NotAuthenticated => "notAuthenticated",
            Self::OAuthNotStarted => "notStarted",
            Self::AccountNotFound => "accountNotFound",
            Self::Profile(_) => "profile",
            Self::SessionRefresh(_) => "sessionRefresh",
            Self::Timeline(_) => "timeline",
            Self::Notifications(_) => "notifications",
            Self::Search(_) => "search",
            Self::Thread(_) => "thread",
            Self::PostAction(_) => "postAction",
            Self::Compose(_) => "compose",
            Self::Follows(_) => "follows",
            Self::Follow(_) => "follow",
            Self::Moderation(_) => "moderation",
            Self::StandardSite(_) => "standardSite",
            Self::Poll(_) => "poll",
            Self::Settings(_) => "settings",
            Self::Chat(_) => "chat",
            Self::ChatNotFollowedBySender(_) => "chatNotFollowedBySender",
            Self::ChatMessagesDisabled(_) => "chatMessagesDisabled",
            Self::ChatBlockedActor(_) => "chatBlockedActor",
            Self::ChatBlockedSubject(_) => "chatBlockedSubject",
            Self::ChatRecipientNotFound(_) => "chatRecipientNotFound",
            Self::ChatAccountSuspended(_) => "chatAccountSuspended",
            Self::ChatOwnerCannotLeave(_) => "chatOwnerCannotLeave",
            Self::ChatInsufficientRole(_) => "chatInsufficientRole",
            Self::ChatConvoLocked(_) => "chatConvoLocked",
            Self::Translate(_) => "translate",
            Self::Notification(_) => "notification",
        }
    }

    pub fn detail(&self) -> Option<&str> {
        match self {
            Self::Init(detail)
            | Self::Authorize(detail)
            | Self::PasswordLogin(detail)
            | Self::Callback(detail)
            | Self::Profile(detail)
            | Self::SessionRefresh(detail)
            | Self::Timeline(detail)
            | Self::Notifications(detail)
            | Self::Search(detail)
            | Self::Thread(detail)
            | Self::PostAction(detail)
            | Self::Compose(detail)
            | Self::Follows(detail)
            | Self::Follow(detail)
            | Self::Moderation(detail)
            | Self::StandardSite(detail)
            | Self::Poll(detail)
            | Self::Settings(detail)
            | Self::Chat(detail)
            | Self::ChatNotFollowedBySender(detail)
            | Self::ChatMessagesDisabled(detail)
            | Self::ChatBlockedActor(detail)
            | Self::ChatBlockedSubject(detail)
            | Self::ChatRecipientNotFound(detail)
            | Self::ChatAccountSuspended(detail)
            | Self::ChatOwnerCannotLeave(detail)
            | Self::ChatInsufficientRole(detail)
            | Self::ChatConvoLocked(detail)
            | Self::Translate(detail)
            | Self::Notification(detail) => Some(detail),
            Self::IncompleteCallback
            | Self::NotAuthenticated
            | Self::OAuthNotStarted
            | Self::AccountNotFound => None,
        }
    }
}

#[derive(Serialize)]
struct AppErrorPayload<'a> {
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<&'a str>,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        AppErrorPayload {
            code: self.code(),
            detail: self.detail(),
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_detail() {
        let value = serde_json::to_value(AppError::Timeline("boom".into())).unwrap();
        assert_eq!(
            value,
            serde_json::json!({ "code": "timeline", "detail": "boom" })
        );
    }

    #[test]
    fn omits_absent_detail() {
        let value = serde_json::to_value(AppError::NotAuthenticated).unwrap();
        assert_eq!(value, serde_json::json!({ "code": "notAuthenticated" }));
    }
}
