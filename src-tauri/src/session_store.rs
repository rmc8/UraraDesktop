use atrium_api::types::string::Did;
use atrium_common::store::Store;
use atrium_oauth::store::session::{Session, SessionStore};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const SERVICE: &str = "com.rmc8.desktop.urara";
const SESSION_USER: &str = "oauth-session";

/// Errors from the OS keychain-backed session store.
#[derive(Debug, Error)]
pub enum SessionStoreError {
    #[error("keychain error: {0}")]
    Keychain(#[from] keyring::Error),
    #[error("session serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("keychain task failed: {0}")]
    Task(String),
}

#[derive(Serialize, Deserialize)]
struct StoredSession {
    did: String,
    session: Session,
}

/// Persists the active OAuth session and `DPoP` key in the OS keychain.
///
/// The app currently supports one active account, so the store keeps a single
/// encrypted entry keyed by the stored subject DID.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeychainSessionStore;

impl KeychainSessionStore {
    pub const fn new() -> Self {
        Self
    }

    /// Load the stored session and its DID for startup restore.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when the keychain cannot be read or the
    /// stored payload is invalid.
    pub async fn load_latest() -> Result<Option<(String, Session)>, SessionStoreError> {
        run_blocking(|| read_entry().map(|stored| stored.map(|s| (s.did, s.session)))).await
    }

    /// Delete any stored session from the OS keychain.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when the keychain cannot be updated.
    pub async fn clear_stored(&self) -> Result<(), SessionStoreError> {
        run_blocking(delete_entry).await
    }
}

impl Store<Did, Session> for KeychainSessionStore {
    type Error = SessionStoreError;

    async fn get(&self, key: &Did) -> Result<Option<Session>, Self::Error> {
        let did = key.as_ref().to_string();
        run_blocking(move || {
            Ok(read_entry()?
                .filter(|stored| stored.did == did)
                .map(|stored| stored.session))
        })
        .await
    }

    async fn set(&self, key: Did, value: Session) -> Result<(), Self::Error> {
        let did = key.as_ref().to_string();
        run_blocking(move || {
            let entry = Entry::new(SERVICE, SESSION_USER)?;
            let payload = StoredSession {
                did,
                session: value,
            };
            entry.set_password(&serde_json::to_string(&payload)?)?;
            Ok(())
        })
        .await
    }

    async fn del(&self, key: &Did) -> Result<(), Self::Error> {
        let did = key.as_ref().to_string();
        run_blocking(move || {
            let stored = read_entry()?;
            if stored.is_some_and(|stored| stored.did == did) {
                delete_entry()?;
            }
            Ok(())
        })
        .await
    }

    async fn clear(&self) -> Result<(), Self::Error> {
        self.clear_stored().await
    }
}

impl SessionStore for KeychainSessionStore {}

fn read_entry() -> Result<Option<StoredSession>, SessionStoreError> {
    let entry = Entry::new(SERVICE, SESSION_USER)?;
    match entry.get_password() {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn delete_entry() -> Result<(), SessionStoreError> {
    let entry = Entry::new(SERVICE, SESSION_USER)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

async fn run_blocking<T, F>(operation: F) -> Result<T, SessionStoreError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, SessionStoreError> + Send + 'static,
{
    tokio::task::spawn_blocking(operation)
        .await
        .map_err(|error| SessionStoreError::Task(error.to_string()))?
}
