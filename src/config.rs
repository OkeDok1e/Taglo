use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LimitsConfig {
    /// None = uncapped, Some(n) = at most n items
    pub max_genres: Option<usize>,
    pub max_artists: Option<usize>,
    pub max_titles: Option<usize>,
    pub max_albums: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub limits: LimitsConfig,
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "Taglo", "Taglo")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    pub fn load() -> Result<Self, Box<dyn Error>> {
        let Some(path) = Self::config_path() else {
            return Ok(Self::default());
        };

        if !path.exists() {
            return Ok(Self::default());
        }

        let raw = fs::read_to_string(&path)?;
        let parsed: AppConfig = toml::from_str(&raw)?;
        Ok(parsed)
    }

    pub fn save(&self) -> Result<PathBuf, Box<dyn Error>> {
        let path = Self::config_path()
            .ok_or("Could not determine configuration directory for this platform.")?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let serialized = toml::to_string_pretty(self)?;
        fs::write(&path, serialized)?;
        Ok(path)
    }
}
