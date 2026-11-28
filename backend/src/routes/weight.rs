use axum::{extract::State, Json};
use chrono::NaiveDate;
use serde::Deserialize;

use crate::{auth::AuthUser, error::AppError, models::WeightLog, AppState};

pub async fn list_weights(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<WeightLog>>, AppError> {
    let logs = sqlx::query_as::<_, WeightLog>(
        "SELECT * FROM weight_logs ORDER BY log_date ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(logs))
}

#[derive(Debug, Deserialize)]
pub struct UpsertWeightRequest {
    pub id: Option<String>,
    pub log_date: NaiveDate,
    pub weight_kg: f64,
    pub note: Option<String>,
}

pub async fn upsert_weight(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertWeightRequest>,
) -> Result<Json<WeightLog>, AppError> {
    if payload.weight_kg <= 20.0 || payload.weight_kg >= 300.0 {
        return Err(AppError::BadRequest("Invalid weight_kg".to_string()));
    }

    let id = payload
        .id
        .unwrap_or_else(|| format!("wt_{}", payload.log_date));

    let row = sqlx::query_as::<_, WeightLog>(
        r#"
        INSERT INTO weight_logs (id, log_date, weight_kg, note, updated_at)
        VALUES ($1, $2, $3, $4, NOW())
        ON CONFLICT (log_date) DO UPDATE SET
            weight_kg = EXCLUDED.weight_kg,
            note = EXCLUDED.note,
            updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(payload.log_date)
    .bind(payload.weight_kg)
    .bind(payload.note.unwrap_or_default())
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(row))
}
