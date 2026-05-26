//! Configuration system

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub disciplines: Vec<String>,
    pub exclude_disciplines: Vec<String>,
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
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| crate::CarsError::ConfigError(format!("failed to read config file: {}", e)))?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| crate::CarsError::ConfigError(format!("failed to parse config: {}", e)))?;
        Ok(config)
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
