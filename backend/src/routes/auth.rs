use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

use crate::{
    auth::{issue_token, verify_pin},
    error::AppError,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct UnlockRequest {
    pub pin: String,
}

#[derive(Debug, Serialize)]
pub struct UnlockResponse {
    pub token: String,
    pub token_type: &'static str,
}

pub async fn unlock(
    State(state): State<AppState>,
    Json(payload): Json<UnlockRequest>,
) -> Result<Json<UnlockResponse>, AppError> {
    if !verify_pin(payload.pin.trim(), &state.config.app_pin) {
        return Err(AppError::Unauthorized("PIN ไม่ถูกต้อง".to_string()));
    }

    let token = issue_token(&state.config.jwt_secret)?;
    Ok(Json(UnlockResponse {
        token,
        token_type: "Bearer",
    }))
}
