use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use atrium_api::types::string::Did;
use atrium_common::store::Store;
use atrium_oauth::store::session::{Session, SessionStore};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const SERVICE: &str = "com.rmc8.desktop.urara";
const SESSION_USER: &str = "oauth-session";

/// Process-local copy of the active session so sign-in still works when the OS
/// keychain cannot be written (e.g. a locked keychain or a bare dev binary).
static CACHED_SESSION: LazyLock<Mutex<Option<StoredSession>>> = LazyLock::new(|| Mutex::new(None));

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

#[derive(Clone, Serialize, Deserialize)]
struct StoredSession {
    did: String,
    session: Session,
}

/// Persists the active OAuth session and `DPoP` key in the OS keychain.
///
/// The app currently supports one active account, so the store keeps a single
/// encrypted entry keyed by the stored subject DID. When the keychain is
/// unavailable, the session stays in memory for the current run.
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
        let stored = run_blocking(read_entry).await?;
        let Some(stored) = stored else {
            return Ok(None);
        };
        let result = (stored.did.clone(), stored.session.clone());
        cache_set(stored);
        Ok(Some(result))
    }

    /// Delete any stored session from the OS keychain and memory cache.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when the keychain cannot be updated.
    pub async fn clear_stored(&self) -> Result<(), SessionStoreError> {
        cache_clear();
        match run_blocking(delete_entry).await {
            Ok(()) => Ok(()),
            Err(SessionStoreError::Keychain(error)) => {
                eprintln!("keychain session delete failed; cleared memory only: {error}");
                Ok(())
            }
            Err(error) => Err(error),
        }
    }
}

impl Store<Did, Session> for KeychainSessionStore {
    type Error = SessionStoreError;

    async fn get(&self, key: &Did) -> Result<Option<Session>, Self::Error> {
        let did = key.as_ref().to_string();
        if let Some(session) = cache_get(&did) {
            return Ok(Some(session));
        }
        let did_for_task = did.clone();
        let stored = run_blocking(move || {
            Ok(read_entry()?
                .filter(|stored| stored.did == did_for_task)
                .map(|stored| stored.session))
        })
        .await?;
        Ok(stored)
    }

    async fn set(&self, key: Did, value: Session) -> Result<(), Self::Error> {
        let payload = StoredSession {
            did: key.as_ref().to_string(),
            session: value,
        };
        let json = serde_json::to_string(&payload)?;
        cache_set(payload);

        match run_blocking(move || write_entry(&json)).await {
            Ok(()) => Ok(()),
            Err(SessionStoreError::Keychain(error)) => {
                eprintln!("keychain unavailable; session kept in memory only: {error}");
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    async fn del(&self, key: &Did) -> Result<(), Self::Error> {
        let did = key.as_ref().to_string();
        cache_remove(&did);
        match run_blocking(delete_entry).await {
            Ok(()) => Ok(()),
            Err(SessionStoreError::Keychain(error)) => {
                eprintln!("keychain session delete failed: {error}");
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    async fn clear(&self) -> Result<(), Self::Error> {
        self.clear_stored().await
    }
}

impl SessionStore for KeychainSessionStore {}

fn cache() -> MutexGuard<'static, Option<StoredSession>> {
    CACHED_SESSION
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

fn cache_get(did: &str) -> Option<Session> {
    cache()
        .as_ref()
        .filter(|stored| stored.did == did)
        .map(|stored| stored.session.clone())
}

fn cache_set(stored: StoredSession) {
    *cache() = Some(stored);
}

fn cache_remove(did: &str) {
    let mut guard = cache();
    if guard.as_ref().is_some_and(|stored| stored.did == did) {
        *guard = None;
    }
}

fn cache_clear() {
    *cache() = None;
}

fn read_entry() -> Result<Option<StoredSession>, SessionStoreError> {
    let entry = Entry::new(SERVICE, SESSION_USER)?;
    match entry.get_password() {
        Ok(json) => Ok(Some(serde_json::from_str(&json)?)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn write_entry(json: &str) -> Result<(), SessionStoreError> {
    let entry = Entry::new(SERVICE, SESSION_USER)?;
    entry.set_password(json)?;
    Ok(())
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
