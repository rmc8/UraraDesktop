use serde::{Serialize, Serializer};
use thiserror::Error;

/// Errors surfaced by the authentication layer and Tauri commands.
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("認証の初期化に失敗しました: {0}")]
    Init(String),
    #[error("ハンドルまたは DID が空です")]
    EmptyHandle,
    #[error("OAuth の開始に失敗しました: {0}")]
    Authorize(String),
    #[error("OAuth コールバックが不完全です")]
    IncompleteCallback,
    #[error("OAuth の完了に失敗しました: {0}")]
    Callback(String),
    #[error("認証が完了していません")]
    NotAuthenticated,
    #[error("プロフィールの取得に失敗しました: {0}")]
    Profile(String),
    #[error("セッションの破棄に失敗しました: {0}")]
    Revoke(String),
}

impl Serialize for AuthError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
