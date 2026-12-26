//! Installed cask state tracking

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Information about an installed cask
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledCask {
    pub version: String,
    pub installed_at: String,
    pub artifact_path: PathBuf,
    #[serde(default)]
    pub auto_updates: bool,
    #[serde(default)]
    pub artifacts: Vec<InstalledArtifact>,
}

/// An artifact that was installed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledArtifact {
    pub artifact_type: String,
    pub source: String,
    pub installed_path: PathBuf,
}

/// Collection of installed casks
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct InstalledCasks {
    #[serde(default)]
    pub casks: BTreeMap<String, InstalledCask>,
}

impl InstalledCasks {
    /// Load installed casks from file
    pub fn load(path: &Path) -> Result<Self> {
        if path.exists() {
            let contents = std::fs::read_to_string(path)
                .map_err(|e| Error::State(format!("Failed to read casks file: {}", e)))?;
            let casks: InstalledCasks = serde_json::from_str(&contents)
                .map_err(|e| Error::State(format!("Failed to parse casks file: {}", e)))?;
            Ok(casks)
        } else {
            Ok(Self::default())
        }
    }

    /// Save installed casks to file
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Error::State(format!("Failed to create directory: {}", e)))?;
        }

        let contents = serde_json::to_string_pretty(self)
            .map_err(|e| Error::State(format!("Failed to serialize casks: {}", e)))?;
        std::fs::write(path, contents)
            .map_err(|e| Error::State(format!("Failed to write casks file: {}", e)))?;
        Ok(())
    }

    /// Add an installed cask
    pub fn add(&mut self, token: &str, cask: InstalledCask) {
        self.casks.insert(token.to_string(), cask);
    }

    /// Remove an installed cask
    pub fn remove(&mut self, token: &str) -> Option<InstalledCask> {
        self.casks.remove(token)
    }

    /// Get an installed cask
    pub fn get(&self, token: &str) -> Option<&InstalledCask> {
        self.casks.get(token)
    }

    /// Get a mutable reference to an installed cask
    pub fn get_mut(&mut self, token: &str) -> Option<&mut InstalledCask> {
        self.casks.get_mut(token)
    }

    /// Check if a cask is installed
    pub fn is_installed(&self, token: &str) -> bool {
        self.casks.contains_key(token)
    }

    /// Get all installed cask tokens
    pub fn tokens(&self) -> impl Iterator<Item = &String> {
        self.casks.keys()
    }

    /// Get count of installed casks
    pub fn count(&self) -> usize {
        self.casks.len()
    }

    /// Iterate over all installed casks
    pub fn iter(&self) -> impl Iterator<Item = (&String, &InstalledCask)> {
        self.casks.iter()
    }
}

/// Simple timestamp
pub fn now_timestamp() -> String {
    stout_state::timestamp::now_utc()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_cask(version: &str) -> InstalledCask {
        InstalledCask {
            version: version.to_string(),
            installed_at: "2026-01-01T00:00:00Z".to_string(),
            artifact_path: PathBuf::from("/Applications/Example.app"),
            auto_updates: false,
            artifacts: Vec::new(),
        }
    }

    #[test]
    fn now_timestamp_is_iso8601_utc() {
        let now = now_timestamp();
        assert!(stout_state::timestamp::is_iso8601_utc(&now), "{now}");
    }

    #[test]
    fn installed_casks_save_and_iterate_in_sorted_order() {
        let mut installed = InstalledCasks::default();
        installed.add("zed", sample_cask("0.1.0"));
        installed.add("alacritty", sample_cask("0.13.0"));
        installed.add("firefox", sample_cask("128.0"));
        installed.add("docker", sample_cask("4.30.0"));

        let tokens: Vec<&str> = installed.tokens().map(String::as_str).collect();
        assert_eq!(tokens, vec!["alacritty", "docker", "firefox", "zed"]);

        let path =
            std::env::temp_dir().join(format!("stout-cask-sorted-{}.json", std::process::id()));
        installed.save(&path).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);

        let positions: Vec<usize> = ["\"alacritty\"", "\"docker\"", "\"firefox\"", "\"zed\""]
            .iter()
            .map(|key| saved.find(key).unwrap_or_else(|| panic!("missing {key}")))
            .collect();
        assert!(
            positions.windows(2).all(|w| w[0] < w[1]),
            "expected sorted JSON keys, got:\n{saved}"
        );

        let loaded: InstalledCasks = serde_json::from_str(&saved).unwrap();
        let loaded_tokens: Vec<&str> = loaded.tokens().map(String::as_str).collect();
        assert_eq!(loaded_tokens, vec!["alacritty", "docker", "firefox", "zed"]);
    }

    #[test]
    fn installed_casks_loads_unsorted_json_file() {
        let raw = r#"{
  "casks": {
    "zed": {
      "version": "0.1.0",
      "installed_at": "2026-01-01T00:00:00Z",
      "artifact_path": "/Applications/Zed.app"
    },
    "alacritty": {
      "version": "0.13.0",
      "installed_at": "2026-01-01T00:00:00Z",
      "artifact_path": "/Applications/Alacritty.app"
    }
  }
}"#;
        let loaded: InstalledCasks = serde_json::from_str(raw).unwrap();
        let tokens: Vec<&str> = loaded.tokens().map(String::as_str).collect();
        assert_eq!(tokens, vec!["alacritty", "zed"]);
    }
}
