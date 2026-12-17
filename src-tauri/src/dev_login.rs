//! Development-only helper: load test accounts from `.env` so `pnpm tauri dev`
//! signs them in automatically through app-password sessions.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

const IDENTIFIER_KEY: &str = "BSKY_IDENTIFIER";
const PASSWORD_KEY: &str = "BSKY_APP_PASSWORD";

/// One account entry read from `.env` / the process environment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DevCredentials {
    pub identifier: String,
    pub password: String,
}

/// Read `.env` (and process environment overrides) and return every configured
/// test account in numeric order: `BSKY_IDENTIFIER`, `_2`, `_3`, ...
pub(crate) fn load_dev_accounts() -> Vec<DevCredentials> {
    let file = find_env_file()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|contents| parse_env_file(&contents))
        .unwrap_or_default();
    let values = merge_process_env(file);
    collect_accounts(&values)
}

fn find_env_file() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("URARA_ENV_FILE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(".env"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join(".env"));
        }
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.env"));
    candidates.into_iter().find(|path| path.is_file())
}

/// Minimal `.env` parser: `KEY=VALUE`, optional `export`, `#` comments, and
/// matching single/double quotes around the value.
pub(crate) fn parse_env_file(contents: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for raw in contents.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line).trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        values.insert(key.to_string(), unquote(value.trim()).to_string());
    }
    values
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

fn merge_process_env(mut values: HashMap<String, String>) -> HashMap<String, String> {
    for (key, value) in std::env::vars() {
        if key.starts_with("BSKY_") {
            values.insert(key, value);
        }
    }
    values
}

/// Collect accounts ordered by suffix number, skipping placeholders from
/// `.example.env` and entries without a password.
pub(crate) fn collect_accounts(values: &HashMap<String, String>) -> Vec<DevCredentials> {
    let mut keys: Vec<(u32, String)> = Vec::new();
    for key in values.keys() {
        let Some(suffix) = key.strip_prefix(IDENTIFIER_KEY) else {
            continue;
        };
        let index = if suffix.is_empty() {
            0
        } else if let Some(number) = suffix.strip_prefix('_') {
            match number.parse::<u32>() {
                Ok(number) if number > 0 => number,
                _ => continue,
            }
        } else {
            continue;
        };
        keys.push((index, key.clone()));
    }
    keys.sort_by_key(|(index, _)| *index);

    let mut accounts = Vec::new();
    for (index, identifier_key) in keys {
        let Some(identifier) = values.get(&identifier_key) else {
            continue;
        };
        let identifier = identifier.trim();
        if identifier.is_empty() || is_placeholder(identifier) {
            continue;
        }
        let password_key = if index == 0 {
            PASSWORD_KEY.to_string()
        } else {
            format!("{PASSWORD_KEY}_{index}")
        };
        let Some(password) = values.get(&password_key) else {
            continue;
        };
        let password = password.trim();
        if password.is_empty() || is_placeholder(password) {
            continue;
        }
        accounts.push(DevCredentials {
            identifier: identifier.to_string(),
            password: password.to_string(),
        });
    }
    accounts
}

fn is_placeholder(value: &str) -> bool {
    value.starts_with("your-") || value.contains("xxxx")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_file_lines_and_quotes() {
        let values = parse_env_file(
            r#"
# comment
BSKY_SERVICE_URL=https://bsky.social
export BSKY_IDENTIFIER="alice.bsky.social"
BSKY_APP_PASSWORD='aaaa-bbbb-cccc-dddd'
IGNORED LINE
"#,
        );

        assert_eq!(
            values.get("BSKY_SERVICE_URL").map(String::as_str),
            Some("https://bsky.social")
        );
        assert_eq!(
            values.get("BSKY_IDENTIFIER").map(String::as_str),
            Some("alice.bsky.social")
        );
        assert_eq!(
            values.get("BSKY_APP_PASSWORD").map(String::as_str),
            Some("aaaa-bbbb-cccc-dddd")
        );
        assert!(!values.contains_key("IGNORED LINE"));
    }

    #[test]
    fn collects_numbered_accounts_in_order_and_skips_placeholders() {
        let mut values = HashMap::new();
        values.insert("BSKY_IDENTIFIER".into(), "your-handle.bsky.social".into());
        values.insert("BSKY_APP_PASSWORD".into(), "xxxx-xxxx-xxxx-xxxx".into());
        values.insert("BSKY_IDENTIFIER_3".into(), "third.bsky.social".into());
        values.insert("BSKY_APP_PASSWORD_3".into(), "3333-3333-3333-3333".into());
        values.insert("BSKY_IDENTIFIER_2".into(), "second.bsky.social".into());
        values.insert("BSKY_APP_PASSWORD_2".into(), "2222-2222-2222-2222".into());
        values.insert("BSKY_IDENTIFIER_4".into(), "no-password.bsky.social".into());
        values.insert("BSKY_OTHER".into(), "ignored".into());

        let accounts = collect_accounts(&values);

        assert_eq!(
            accounts,
            vec![
                DevCredentials {
                    identifier: "second.bsky.social".into(),
                    password: "2222-2222-2222-2222".into(),
                },
                DevCredentials {
                    identifier: "third.bsky.social".into(),
                    password: "3333-3333-3333-3333".into(),
                },
            ]
        );
    }

    #[test]
    fn returns_empty_when_nothing_is_configured() {
        assert!(collect_accounts(&HashMap::new()).is_empty());
    }
}
