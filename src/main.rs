use axum::{
    Router, routing::post
};
use rusqlite::Result;
use serde::Deserialize;
use std::{fs, path::{Path, PathBuf}};
use directories::ProjectDirs;

mod database;

use database::create::create_database;

#[derive(Clone)]
struct  AppState {
    config_dir: PathBuf,
    data_dir: PathBuf,
    config: Config
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let dirs = init_dirs()?;
    let config = access_config(dirs.config_dir())?;

    let state = AppState {
        config_dir: dirs.config_local_dir().to_path_buf(),
        data_dir: dirs.data_local_dir().to_path_buf(),
        config
    };

    let app = Router::new().route("/create", post(create_database)).with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn init_dirs() -> Result<ProjectDirs, Box<dyn std::error::Error>> {
    let proj_dirs = ProjectDirs::from("com", "brijorn", "dg-server")
    .ok_or("Could not determine project directories")?;

    fs::create_dir_all(proj_dirs.config_local_dir())?;
    fs::create_dir_all(proj_dirs.data_local_dir())?;

    Ok(proj_dirs)
}

#[derive(Deserialize, Clone)]
struct Config {
    api_key: Option<String>
}

fn access_config(config_dir: &Path) -> Result<Config, Box<dyn std::error::Error>> {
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