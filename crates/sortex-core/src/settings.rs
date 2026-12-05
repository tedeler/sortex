//! Settings (JSON in the config directory) and the API token (system keyring:
//! KWallet / Secret Service on KDE, Keychain on macOS, Credential Manager on
//! Windows). The token is never written to a file.

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub paperless_url: String,
    pub output_dir: String,
    /// 1 (strict) … 10 (generous)
    pub blank_sensitivity: u8,
    /// "system", "light" or "dark"
    pub theme: String,
    pub update_url: String,
    pub last_run_dir: String,
    pub last_open_dir: String,
    /// Recently opened or saved descriptions (run.json), newest first.
    pub recent_files: Vec<String>,
}

/// Where releases come from.
pub const DEFAULT_UPDATE_URL: &str = "https://github.com/tedeler/sortex";

impl Default for Settings {
    fn default() -> Self {
        let docs = directories::UserDirs::new()
            .and_then(|u| u.document_dir().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        Settings {
            paperless_url: "http://paperless.local:8000".into(),
            output_dir: docs.join("Sortex").to_string_lossy().into_owned(),
            blank_sensitivity: 5,
            theme: "system".into(),
            update_url: DEFAULT_UPDATE_URL.into(),
            last_run_dir: String::new(),
            last_open_dir: String::new(),
            recent_files: Vec::new(),
        }
    }
}

pub fn dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("de", "sortex", "sortex")
}

pub fn config_file() -> PathBuf {
    std::env::var_os("SORTEX_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs().map(|d| d.config_dir().to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("settings.json")
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("SORTEX_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs().map(|d| d.data_dir().to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn cache_dir() -> PathBuf {
    std::env::var_os("SORTEX_CACHE_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs().map(|d| d.cache_dir().to_path_buf()))
        .unwrap_or_else(|| std::env::temp_dir().join("sortex"))
}

pub fn autosave_file() -> PathBuf {
    data_dir().join("autosave.json")
}

pub fn keyword_cache_file() -> PathBuf {
    data_dir().join("keywords.json")
}

impl Settings {
    pub fn load() -> Self {
        Self::load_from(&config_file())
    }

    pub fn load_from(path: &Path) -> Self {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        // early versions stored a placeholder repository
        if s.update_url.contains("/OWNER/") || s.update_url.trim().is_empty() {
            s.update_url = DEFAULT_UPDATE_URL.into();
        }
        s
    }

    /// Put `path` at the top of the recent files (at most [`MAX_RECENT`]).
    pub fn add_recent(&mut self, path: &Path) {
        let p = path.to_string_lossy().into_owned();
        self.recent_files.retain(|r| *r != p);
        self.recent_files.insert(0, p);
        self.recent_files.truncate(MAX_RECENT);
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&config_file())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?).context("Einstellungen lassen sich nicht speichern")
    }
}

pub const MAX_RECENT: usize = 8;

const KEYRING_SERVICE: &str = "de.sortex.app";
const KEYRING_USER: &str = "paperless-api-token";

/// Read the token from the system keyring.
pub fn load_token() -> Result<Option<String>> {
    if std::env::var_os("SORTEX_TOKEN").is_some() {
        return Ok(std::env::var("SORTEX_TOKEN").ok());
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).context("Schlüsselbund nicht verfügbar")?;
    match entry.get_password() {
        Ok(t) => Ok(Some(t)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(anyhow::anyhow!("Schlüsselbund: {e}")),
    }
}

/// Store the token in the system keyring (empty token deletes it).
pub fn store_token(token: &str) -> Result<()> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).context("Schlüsselbund nicht verfügbar")?;
    if token.is_empty() {
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(anyhow::anyhow!("Schlüsselbund: {e}")),
        }
    } else {
        entry.set_password(token).map_err(|e| anyhow::anyhow!("Schlüsselbund: {e}"))
    }
}

/// Keywords seen in Paperless the last time a connection existed.
pub fn load_keyword_cache() -> Vec<String> {
    std::fs::read_to_string(keyword_cache_file())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save_keyword_cache(keywords: &[String]) -> Result<()> {
    let f = keyword_cache_file();
    if let Some(d) = f.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(f, serde_json::to_string(keywords)?)?;
    Ok(())
}
