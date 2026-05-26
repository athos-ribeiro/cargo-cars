//! Configuration system

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub disciplines: Vec<String>,
    pub exclude_disciplines: Vec<String>,
    #[serde(skip)]
    pub discipline_options: HashMap<String, HashMap<String, String>>,
}

/// File-level config format with `[cars]` section and optional `[disciplines.*]` tables.
#[derive(Debug, Deserialize)]
struct ConfigFile {
    cars: Option<CarsSection>,
    disciplines: Option<HashMap<String, HashMap<String, String>>>,
}

#[derive(Debug, Deserialize)]
struct CarsSection {
    disciplines: Option<Vec<String>>,
    exclude_disciplines: Option<Vec<String>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            disciplines: vec![
                "cosmetic".to_string(),
                "naming".to_string(),
                "import".to_string(),
                "pattern_matching".to_string(),
                "code".to_string(),
                "error_panic".to_string(),
                "function".to_string(),
                "ordering".to_string(),
                "unsafe_code".to_string(),
                "structural".to_string(),
                "comment".to_string(),
            ],
            exclude_disciplines: vec![],
            discipline_options: HashMap::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| crate::CarsError::ConfigError(format!("failed to read config file: {}", e)))?;
        
        // Try structured format first ([cars] + [disciplines.*])
        if let Ok(file_config) = toml::from_str::<ConfigFile>(&content) {
            if file_config.cars.is_some() || file_config.disciplines.is_some() {
                let cars = file_config.cars.unwrap_or(CarsSection {
                    disciplines: None,
                    exclude_disciplines: None,
                });
                let default = Config::default();
                return Ok(Config {
                    disciplines: cars.disciplines.unwrap_or(default.disciplines),
                    exclude_disciplines: cars.exclude_disciplines.unwrap_or(default.exclude_disciplines),
                    discipline_options: file_config.disciplines.unwrap_or_default(),
                });
            }
        }

        // Fall back to flat format
        let config: Config = toml::from_str(&content)
            .map_err(|e| crate::CarsError::ConfigError(format!("failed to parse config: {}", e)))?;
        Ok(config)
    }

    /// Get an option for a specific discipline.
    pub fn get_discipline_option(&self, discipline: &str, key: &str) -> Option<&str> {
        self.discipline_options.get(discipline)?.get(key).map(|s| s.as_str())
    }

    /// Search for .cars.toml in the current directory and parents.
    pub fn find_workspace_config() -> Option<PathBuf> {
        let mut current = std::env::current_dir().ok()?;
        loop {
            let config_path = current.join(".cars.toml");
            if config_path.exists() {
                return Some(config_path);
            }
            if !current.pop() {
                break;
            }
        }
        None
    }

    /// Returns true if a discipline should be checked.
    pub fn should_check_discipline(&self, id: &str) -> bool {
        if !self.exclude_disciplines.is_empty() && self.exclude_disciplines.contains(&id.to_string()) {
            return false;
        }
        if !self.disciplines.is_empty() {
            return self.disciplines.contains(&id.to_string());
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_has_all_disciplines() {
        let config = Config::default();
        assert_eq!(config.disciplines.len(), 11);
        assert!(config.disciplines.contains(&"cosmetic".to_string()));
        assert!(config.disciplines.contains(&"comment".to_string()));
    }

    #[test]
    fn test_should_check_discipline() {
        let config = Config::default();
        assert!(config.should_check_discipline("cosmetic"));
        assert!(config.should_check_discipline("naming"));
    }

    #[test]
    fn test_should_check_discipline_excluded() {
        let mut config = Config::default();
        config.exclude_disciplines = vec!["cosmetic".to_string()];
        assert!(!config.should_check_discipline("cosmetic"));
        assert!(config.should_check_discipline("naming"));
    }

    #[test]
    fn test_load_config_from_toml() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join(".cars.toml");
        std::fs::write(&config_path, r#"
disciplines = ["cosmetic", "naming"]
exclude_disciplines = []
"#).unwrap();
        let config = Config::load(&config_path).unwrap();
        assert_eq!(config.disciplines.len(), 2);
    }

    #[test]
    fn test_load_config_invalid_file() {
        let path = Path::new("/nonexistent/.cars.toml");
        assert!(Config::load(path).is_err());
    }
}
