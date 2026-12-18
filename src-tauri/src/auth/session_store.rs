use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use atrium_api::types::string::Did;
use atrium_common::store::Store;
use atrium_oauth::store::session::{Session, SessionStore};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::auth::AccountSummary;

const SERVICE: &str = "com.rmc8.desktop.urara";
const ACCOUNTS_USER: &str = "oauth-accounts";
const LEGACY_SESSION_USER: &str = "oauth-session";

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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct StoredAccounts {
    #[serde(default)]
    active: Option<String>,
    #[serde(default)]
    accounts: BTreeMap<String, StoredAccount>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredAccount {
    session: Session,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    summary: Option<AccountSummary>,
}

#[derive(Deserialize)]
struct LegacyStoredSession {
    did: String,
    session: Session,
}

/// Snapshot of the persisted account directory used at startup.
pub struct AccountDirectory {
    pub active: Option<String>,
    pub accounts: Vec<(String, Option<AccountSummary>)>,
}

/// Process-local mirror of stored accounts, so signing in and switching still
/// work when the OS keychain cannot be written (locked keychain, bare dev
/// binary), and so OAuth lookups do not hit the keychain on every API call.
static CACHE: LazyLock<Mutex<StoredAccounts>> =
    LazyLock::new(|| Mutex::new(StoredAccounts::default()));
/// Serializes keychain writes so a newer snapshot cannot be overwritten by an
/// earlier snapshot that finishes its blocking write later.
static PERSIST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// Last snapshot successfully written to the keychain, so unchanged refreshes
/// and restarts do not trigger redundant keychain prompts.
static LAST_PERSISTED: LazyLock<Mutex<Option<String>>> = LazyLock::new(|| Mutex::new(None));

/// Persists OAuth sessions and `DPoP` keys per DID in the OS keychain.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeychainSessionStore;

impl KeychainSessionStore {
    pub const fn new() -> Self {
        Self
    }

    /// Load saved accounts from the keychain into the process cache.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when the stored payload cannot be read or
    /// parsed. Platform access failures degrade to an empty in-memory store.
    pub async fn load_directory() -> Result<AccountDirectory, SessionStoreError> {
        match run_blocking(read_store).await {
            Ok(stored) => {
                let json = serde_json::to_string(&stored)?;
                *cache() = stored;
                *last_persisted() = Some(json);
            }
            Err(SessionStoreError::Keychain(error)) => {
                eprintln!("keychain unavailable; accounts stay in memory for this run: {error}");
            }
            Err(error) => return Err(error),
        }

        let guard = cache();
        Ok(AccountDirectory {
            active: guard.active.clone(),
            accounts: guard
                .accounts
                .iter()
                .map(|(did, account)| (did.clone(), account.summary.clone()))
                .collect(),
        })
    }

    /// Store the profile summary for an already saved OAuth account.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when a non-platform storage error occurs.
    pub async fn save_summary(summary: &AccountSummary) -> Result<(), SessionStoreError> {
        {
            let mut guard = cache();
            if let Some(account) = guard.accounts.get_mut(&summary.did) {
                account.summary = Some(summary.clone());
            }
        }
        persist().await
    }

    /// Store an account's profile summary and, when provided, mark it active in
    /// a single keychain write.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when a non-platform storage error occurs.
    pub async fn save_account(
        summary: &AccountSummary,
        active: Option<&str>,
    ) -> Result<(), SessionStoreError> {
        {
            let mut guard = cache();
            if let Some(account) = guard.accounts.get_mut(&summary.did) {
                account.summary = Some(summary.clone());
            }
            if let Some(did) = active {
                guard.active = Some(did.to_string());
            }
        }
        persist().await
    }

    /// Remember which saved OAuth account should restore on launch.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when a non-platform storage error occurs.
    pub async fn set_active(did: Option<&str>) -> Result<(), SessionStoreError> {
        cache().active = did.map(str::to_string);
        persist().await
    }

    /// Remove one saved account and clear it as active if needed.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when a non-platform storage error occurs.
    pub async fn remove_account(did: &str) -> Result<(), SessionStoreError> {
        {
            let mut guard = cache();
            guard.accounts.remove(did);
            if guard.active.as_deref() == Some(did) {
                guard.active = None;
            }
        }
        persist().await
    }

    /// Delete every stored account from the OS keychain and memory cache.
    ///
    /// # Errors
    ///
    /// Returns [`SessionStoreError`] when the keychain cannot be updated.
    pub async fn clear_stored(&self) -> Result<(), SessionStoreError> {
        *cache() = StoredAccounts::default();
        *last_persisted() = None;
        match run_blocking(delete_entries).await {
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

    fn get(
        &self,
        key: &Did,
    ) -> impl std::future::Future<Output = Result<Option<Session>, Self::Error>> + Send {
        let did = key.as_ref().to_string();
        std::future::ready(Ok(cache().accounts.get(&did).map(|a| a.session.clone())))
    }

    async fn set(&self, key: Did, value: Session) -> Result<(), Self::Error> {
        let did = key.as_ref().to_string();
        {
            let mut guard = cache();
            guard
                .accounts
                .entry(did)
                .and_modify(|account| account.session = value.clone())
                .or_insert(StoredAccount {
                    session: value,
                    summary: None,
                });
        }
        persist().await
    }

    async fn del(&self, key: &Did) -> Result<(), Self::Error> {
        let did = key.as_ref().to_string();
        {
            let mut guard = cache();
            guard.accounts.remove(&did);
            if guard.active.as_deref() == Some(&did) {
                guard.active = None;
            }
        }
        persist().await
    }

    async fn clear(&self) -> Result<(), Self::Error> {
        self.clear_stored().await
    }
}

impl SessionStore for KeychainSessionStore {}

fn cache() -> MutexGuard<'static, StoredAccounts> {
    // The critical sections only clone or replace plain map values, so a
    // poisoned lock cannot leave the cache in an inconsistent state.
    CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn last_persisted() -> MutexGuard<'static, Option<String>> {
    LAST_PERSISTED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

async fn persist() -> Result<(), SessionStoreError> {
    // Held across the blocking keychain write to keep writes ordered; the
    // lock is tokio's async mutex, so awaiting it does not block a runtime
    // worker thread.
    let _guard = PERSIST_LOCK.lock().await;
    let snapshot = cache().clone();
    let json = serde_json::to_string(&snapshot)?;
    if last_persisted().as_deref() == Some(json.as_str()) {
        return Ok(());
    }
    let write_json = json.clone();
    match run_blocking(move || write_store(&write_json)).await {
        Ok(()) => {
            *last_persisted() = Some(json);
            Ok(())
        }
        Err(SessionStoreError::Keychain(error)) => {
            eprintln!("keychain unavailable; sessions kept in memory only: {error}");
            Ok(())
        }
        Err(error) => Err(error),
    }
}

fn read_store() -> Result<StoredAccounts, SessionStoreError> {
    let entry = Entry::new(SERVICE, ACCOUNTS_USER)?;
    match entry.get_password() {
        Ok(json) => Ok(serde_json::from_str(&json)?),
        Err(keyring::Error::NoEntry) => read_legacy_store(),
        Err(error) => Err(error.into()),
    }
}

fn read_legacy_store() -> Result<StoredAccounts, SessionStoreError> {
    let entry = Entry::new(SERVICE, LEGACY_SESSION_USER)?;
    match entry.get_password() {
        Ok(json) => {
            let legacy: LegacyStoredSession = serde_json::from_str(&json)?;
            let mut accounts = BTreeMap::new();
            accounts.insert(
                legacy.did.clone(),
                StoredAccount {
                    session: legacy.session,
                    summary: None,
                },
            );
            Ok(StoredAccounts {
                active: Some(legacy.did),
                accounts,
            })
        }
        Err(keyring::Error::NoEntry) => Ok(StoredAccounts::default()),
        Err(error) => Err(error.into()),
    }
}

fn write_store(json: &str) -> Result<(), SessionStoreError> {
    let entry = Entry::new(SERVICE, ACCOUNTS_USER)?;
    entry.set_password(json)?;
    Ok(())
}

fn delete_entries() -> Result<(), SessionStoreError> {
    for user in [ACCOUNTS_USER, LEGACY_SESSION_USER] {
        let entry = Entry::new(SERVICE, user)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialized_snapshot_is_stable_across_round_trips() {
        let stored = StoredAccounts {
            active: Some("did:plc:test".to_string()),
            accounts: BTreeMap::new(),
        };
        let json = serde_json::to_string(&stored).expect("serialize snapshot");
        let parsed: StoredAccounts = serde_json::from_str(&json).expect("parse snapshot");
        assert_eq!(
            serde_json::to_string(&parsed).expect("re-serialize snapshot"),
            json
        );
    }
}
