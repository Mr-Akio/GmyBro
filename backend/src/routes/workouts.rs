use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{split_for_date, ExerciseDto, ExerciseRow, SetLogEntry, WorkoutLogDto, WorkoutLogRow},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct TodayQuery {
    pub date: Option<NaiveDate>,
    pub split: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExerciseWithPrevious {
    pub exercise: ExerciseDto,
    pub previous_log: Option<WorkoutLogDto>,
    pub today_log: Option<WorkoutLogDto>,
}

#[derive(Debug, Serialize)]
pub struct TodayWorkoutResponse {
    pub date: NaiveDate,
    pub scheduled_split: String,
    pub active_split: String,
    pub exercises: Vec<ExerciseWithPrevious>,
}

pub async fn get_today_workout(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<TodayQuery>,
) -> Result<Json<TodayWorkoutResponse>, AppError> {
    let date = query.date.unwrap_or_else(|| Utc::now().date_naive());
    let scheduled_split = split_for_date(date).to_string();
    let active_split = query
        .split
        .filter(|s| matches!(s.as_str(), "upper_a" | "lower_a" | "upper_b" | "lower_b" | "rest"))
        .unwrap_or_else(|| scheduled_split.clone());

    if active_split == "rest" {
        return Ok(Json(TodayWorkoutResponse {
            date,
            scheduled_split,
            active_split,
            exercises: Vec::new(),
        }));
    }

    let exercise_rows = sqlx::query_as::<_, ExerciseRow>(
        "SELECT * FROM exercises WHERE split_key = $1 AND active = TRUE ORDER BY sort_order ASC",
    )
    .bind(&active_split)
    .fetch_all(&state.pool)
    .await?;

    let today_rows = sqlx::query_as::<_, WorkoutLogRow>(
        "SELECT * FROM workout_logs WHERE workout_date = $1 AND split_key = $2",
    )
    .bind(date)
    .bind(&active_split)
    .fetch_all(&state.pool)
    .await?;

    let mut today_map: HashMap<String, WorkoutLogDto> = today_rows
        .into_iter()
        .map(|r| (r.exercise_id.clone(), WorkoutLogDto::from(r)))
        .collect();

    let prev_rows = sqlx::query_as::<_, WorkoutLogRow>(
        r#"
        SELECT DISTINCT ON (exercise_id) *
        FROM workout_logs
        WHERE split_key = $1 AND workout_date < $2
        ORDER BY exercise_id, workout_date DESC, completed_at DESC
        "#,
    )
    .bind(&active_split)
    .bind(date)
    .fetch_all(&state.pool)
    .await?;

    let mut prev_map: HashMap<String, WorkoutLogDto> = prev_rows
        .into_iter()
        .map(|r| (r.exercise_id.clone(), WorkoutLogDto::from(r)))
        .collect();

    let exercises = exercise_rows
        .into_iter()
        .map(|row| {
            let ex = ExerciseDto::from(row);
            let today_log = today_map.remove(&ex.id);
            let previous_log = prev_map.remove(&ex.id);
            ExerciseWithPrevious {
                exercise: ex,
                previous_log,
                today_log,
            }
        })
        .collect();

    Ok(Json(TodayWorkoutResponse {
        date,
        scheduled_split,
        active_split,
        exercises,
    }))
}

#[derive(Debug, Deserialize)]
pub struct LogWorkoutRequest {
    pub id: Option<String>,
    pub workout_date: NaiveDate,
    pub split_key: String,
    pub exercise_id: String,
    pub tier_index: i32,
    pub tier_name: String,
    pub sets_data: Vec<SetLogEntry>,
    pub fatigue: String,
}

pub async fn upsert_workout_log(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<LogWorkoutRequest>,
) -> Result<Json<WorkoutLogDto>, AppError> {
    if !matches!(payload.fatigue.as_str(), "easy" | "good" | "exhausted") {
        return Err(AppError::BadRequest("Invalid fatigue rating".to_string()));
    }

    let id = payload
        .id
        .unwrap_or_else(|| format!("{}_{}", payload.workout_date, payload.exercise_id));

    let row = sqlx::query_as::<_, WorkoutLogRow>(
        r#"
        INSERT INTO workout_logs (
            id, workout_date, split_key, exercise_id, tier_index, tier_name, sets_data, fatigue, completed_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW(), NOW())
        ON CONFLICT (id) DO UPDATE SET
            workout_date = EXCLUDED.workout_date,
            split_key = EXCLUDED.split_key,
            exercise_id = EXCLUDED.exercise_id,
            tier_index = EXCLUDED.tier_index,
            tier_name = EXCLUDED.tier_name,
            sets_data = EXCLUDED.sets_data,
            fatigue = EXCLUDED.fatigue,
            updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(payload.workout_date)
    .bind(payload.split_key)
    .bind(payload.exercise_id)
    .bind(payload.tier_index)
    .bind(payload.tier_name)
    .bind(json!(payload.sets_data))
    .bind(payload.fatigue)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(WorkoutLogDto::from(row)))
}
