use std::collections::HashMap;

use axum::{Json, extract::State, http::StatusCode};
use rusqlite::Connection;
use serde::Deserialize;

use crate::AppState;

#[derive(Deserialize)]
pub struct CreateDatabase {
    name: String,
    tables: Option<Vec<DatabaseTable>>,
}

#[derive(Deserialize)]
pub struct DatabaseTable {
    name: String,
    columns: HashMap<String, String>,
}

pub async fn create_database(
    State(state): State<AppState>,
    Json(payload): Json<CreateDatabase>,
) -> (StatusCode, String) {
    let database_path = state.data_dir.join("databases").join(&payload.name);

    let conn = match Connection::open(database_path) {
        Ok(conn) => conn,
        Err(err) => {
            let err_message: String = err
                .sqlite_error()
                .map(|sqlite_error| format!("Sqlite Error: {:?}", sqlite_error))
                .unwrap_or_else(|| format!("Sqlite Error: Failed to create database"));

            return (StatusCode::SERVICE_UNAVAILABLE, err_message);
        }
    };

    if let Some(tables) = &payload.tables {
        for table in tables {
            // SQLITE requires a table to have columns
            if table.columns.is_empty() {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("Table {} must have at least one column", table.name),
                );
            }

            // Reject invalid names
            if !is_valid_identifier(&table.name) {
                return (StatusCode::BAD_REQUEST, "Invalid table name".into());
            }
            let mut column_defs = vec!["id INTEGER PRIMARY KEY".to_string()];

            for (column_name, column_type) in &table.columns {

                if !is_valid_identifier(&column_name) {
                    return (
                        StatusCode::BAD_REQUEST,
                        format!("Invalid column name: {}", column_name),
                    );
                }
                if !is_valid_sqlite_type(&column_type) {
                    return (
                        StatusCode::BAD_REQUEST,
                        format!(
                            "Table {}, Column {}, Invalid type: {}",
                            &table.name, column_name, column_type
                        ),
                    );
                }
                column_defs.push(format!("{} {}", column_name, column_type.to_ascii_uppercase()));
            }

            if let Err(e) = conn.execute("CREATE TABLE IF NOT EXISTS {} ({})", [&table.name, &column_defs.join(", ")]) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Failed to create table: {}", e)
                )
            };
        }
    }

    println!("{}", payload.name);

    (StatusCode::ACCEPTED, "success".to_string())
}

fn is_valid_identifier(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn is_valid_sqlite_type(t: &str) -> bool {
    matches!(
        t.to_uppercase().as_str(),
        "TEXT" | "INTEGER" | "REAL" | "BLOB"
    )
}
