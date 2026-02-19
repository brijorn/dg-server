use axum::{Router, middleware, routing::post};
use directories::ProjectDirs;
use rusqlite::Result;
use std::{fs, path::PathBuf};

mod auth;
mod config;
mod database;

use database::create::create_database;

use crate::config::Config;

#[derive(Clone)]
struct AppState {
    config_dir: PathBuf,
    data_dir: PathBuf,
    config: Config,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dirs = init_dirs()?;
    let mut config = config::access_config(dirs.config_dir())?;

    if config.api_key.is_none() {
        config.api_key = Some(Config::generate_api_key());
        config.save(dirs.config_local_dir())?;
    }
    let state = AppState {
        config_dir: dirs.config_local_dir().to_path_buf(),
        data_dir: dirs.data_local_dir().to_path_buf(),
        config,
    };

    let app = Router::new()
        .route("/create", post(create_database))
        .layer(middleware::from_fn_with_state(state.clone(), auth::verify_api_key))
        .with_state(state);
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
