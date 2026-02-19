use std::{fs, path::Path};

use rand::{RngExt, distr::Alphanumeric};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub api_key: Option<String>,
}

impl Config {
    pub fn generate_api_key() -> String {
        rand::rng()
            .sample_iter(&Alphanumeric)
            .take(32)
            .map(|b| b as char)
            .collect()
    }

    pub fn save(&mut self, config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let toml_string = toml::to_string(self)?;
        fs::write(config_path, toml_string)?;

        Ok(())
    }
}
pub fn access_config(config_dir: &Path) -> Result<Config, Box<dyn std::error::Error>> {
    let config_file_path = config_dir.join("config.toml");

    if !config_file_path.exists() {
        let default_config = r#"
        data_dir = ""
        api_key = ""
        "#;

        fs::write(&config_file_path, default_config)?;
    }

    let contents = fs::read_to_string(&config_file_path)?;

    let config: Config = toml::from_str(&contents)?;

    Ok(config)
}
