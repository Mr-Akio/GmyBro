use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{AppSettings, ExerciseDto, ExerciseRow, NutritionChecklistItem},
    AppState,
};

#[derive(Debug, Serialize)]
pub struct RoutinesPayload {
    pub settings: AppSettings,
    pub exercises: Vec<ExerciseDto>,
    pub checklist_items: Vec<NutritionChecklistItem>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsInput {
    pub start_weight: f64,
    pub target_weight_min: f64,
    pub target_weight_max: f64,
    pub default_rest_seconds: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpsertExerciseInput {
    pub id: String,
    pub split_key: String,
    pub sort_order: i32,
    pub name_en: String,
    pub name_th: String,
    pub muscle_group: String,
    pub metric_type: String,
    pub per_side: bool,
    pub target_sets: i32,
    pub target_min: i32,
    pub target_max: i32,
    pub tiers: Vec<String>,
    pub current_tier_index: i32,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoutinesRequest {
    pub settings: Option<UpdateSettingsInput>,
    pub exercises: Option<Vec<UpsertExerciseInput>>,
}

pub async fn get_routines(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<RoutinesPayload>, AppError> {
    let settings = sqlx::query_as::<_, AppSettings>("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let rows = sqlx::query_as::<_, ExerciseRow>(
        "SELECT * FROM exercises ORDER BY split_key ASC, sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let checklist_items = sqlx::query_as::<_, NutritionChecklistItem>(
        "SELECT * FROM nutrition_checklist_items WHERE active = TRUE ORDER BY sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(RoutinesPayload {
        settings,
        exercises: rows.into_iter().map(ExerciseDto::from).collect(),
        checklist_items,
    }))
}

pub async fn update_routines(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateRoutinesRequest>,
) -> Result<Json<RoutinesPayload>, AppError> {
    if let Some(s) = payload.settings {
        sqlx::query(
            r#"
            UPDATE app_settings
            SET start_weight = $1,
                target_weight_min = $2,
                target_weight_max = $3,
                default_rest_seconds = $4,
                updated_at = NOW()
            WHERE id = 1
            "#,
        )
        .bind(s.start_weight)
        .bind(s.target_weight_min)
        .bind(s.target_weight_max)
        .bind(s.default_rest_seconds)
        .execute(&state.pool)
        .await?;
    }

    if let Some(exercises) = payload.exercises {
        for ex in exercises {
            if ex.metric_type != "reps" && ex.metric_type != "hold_seconds" {
                return Err(AppError::BadRequest(format!(
                    "Invalid metric_type for {}",
                    ex.id
                )));
            }
            sqlx::query(
                r#"
                INSERT INTO exercises (
                    id, split_key, sort_order, name_en, name_th, muscle_group,
                    metric_type, per_side, target_sets, target_min, target_max,
                    tiers, current_tier_index, notes, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, NOW())
                ON CONFLICT (id) DO UPDATE SET
                    split_key = EXCLUDED.split_key,
                    sort_order = EXCLUDED.sort_order,
                    name_en = EXCLUDED.name_en,
                    name_th = EXCLUDED.name_th,
                    muscle_group = EXCLUDED.muscle_group,
                    metric_type = EXCLUDED.metric_type,
                    per_side = EXCLUDED.per_side,
                    target_sets = EXCLUDED.target_sets,
                    target_min = EXCLUDED.target_min,
                    target_max = EXCLUDED.target_max,
                    tiers = EXCLUDED.tiers,
                    current_tier_index = EXCLUDED.current_tier_index,
                    notes = EXCLUDED.notes,
                    updated_at = NOW()
                "#,
            )
            .bind(ex.id)
            .bind(ex.split_key)
            .bind(ex.sort_order)
            .bind(ex.name_en)
            .bind(ex.name_th)
            .bind(ex.muscle_group)
            .bind(ex.metric_type)
            .bind(ex.per_side)
            .bind(ex.target_sets)
            .bind(ex.target_min)
            .bind(ex.target_max)
            .bind(json!(ex.tiers))
            .bind(ex.current_tier_index)
            .bind(ex.notes)
            .execute(&state.pool)
            .await?;
        }
    }

    get_routines(_auth, State(state)).await
}
