use axum::{extract::{Request, State}, http::StatusCode, middleware::Next, response::{IntoResponse, Response}};

use crate::AppState;

pub async fn verify_api_key(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(auth) = request.headers().get("AUTHORIZATION") else {
        return (StatusCode::UNAUTHORIZED, "Missing Authorization").into_response();
    };
    
    let Ok(auth_str) = auth.to_str() else {
        return (StatusCode::BAD_REQUEST, "Could not read API Key").into_response();
    };


    let Some(trimmmed_auth_str) = auth_str.strip_prefix("Bearer ") else {
        return (StatusCode::BAD_REQUEST, "Failed to retreive API Key").into_response();
    };

    let Some(configured_key) = state.config.api_key else {
        return (StatusCode::UNAUTHORIZED, "API Key not yet configured.").into_response();
    };


    if !configured_key.eq(trimmmed_auth_str) {
        return (StatusCode::UNAUTHORIZED, "Invalid API key").into_response();
    }



    next.run(request).await
}