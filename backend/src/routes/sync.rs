use axum::{extract::State, Json};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{
        deserialize_rounded_i32, AiMealItem, AppSettings, ExerciseDto, ExerciseRow,
        NutritionChecklistItem, NutritionLogDto, NutritionLogRow, SetLogEntry, WeightLog,
        WorkoutLogDto, WorkoutLogRow,
    },
    routes::{
        nutrition::ChecklistItemInput,
        routines::{UpdateSettingsInput, UpsertExerciseInput},
    },
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct SyncWorkoutLogInput {
    pub id: String,
    pub workout_date: NaiveDate,
    pub split_key: String,
    pub exercise_id: String,
    pub tier_index: i32,
    pub tier_name: String,
    pub sets_data: Vec<SetLogEntry>,
    pub fatigue: String,
}

#[derive(Debug, Deserialize)]
pub struct SyncNutritionLogInput {
    pub log_date: NaiveDate,
    pub checked_item_ids: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub gainer_scoops: i32,
    pub protein_snacks: String,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub estimated_kcal: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub estimated_protein_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub estimated_carbs_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub estimated_fat_g: i32,
    #[serde(default)]
    pub ai_entries: Vec<AiMealItem>,
    #[serde(default)]
    pub ai_tip: String,
}

#[derive(Debug, Deserialize)]
pub struct SyncWeightLogInput {
    pub id: String,
    pub log_date: NaiveDate,
    pub weight_kg: f64,
    pub note: String,
}

#[derive(Debug, Deserialize)]
pub struct SyncRequest {
    pub settings: Option<UpdateSettingsInput>,
    pub exercises: Option<Vec<UpsertExerciseInput>>,
    pub checklist_items: Option<Vec<ChecklistItemInput>>,
    pub workout_logs: Option<Vec<SyncWorkoutLogInput>>,
    pub nutrition_logs: Option<Vec<SyncNutritionLogInput>>,
    pub weight_logs: Option<Vec<SyncWeightLogInput>>,
}

#[derive(Debug, Serialize)]
pub struct SyncResponse {
    pub settings: AppSettings,
    pub exercises: Vec<ExerciseDto>,
    pub checklist_items: Vec<NutritionChecklistItem>,
    pub workout_logs: Vec<WorkoutLogDto>,
    pub nutrition_logs: Vec<NutritionLogDto>,
    pub weight_logs: Vec<WeightLog>,
}

/// Idempotent push+pull sync for offline-first mobile PWA clients.
pub async fn sync_all(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<SyncRequest>,
) -> Result<Json<SyncResponse>, AppError> {
    let mut tx = state.pool.begin().await?;

    if let Some(s) = payload.settings {
        sqlx::query(
            r#"
            UPDATE app_settings
            SET start_weight = $1,
                target_weight_min = $2,
                target_weight_max = $3,
                default_rest_seconds = $4,
                height_cm = $5,
                age = $6,
                sex = $7,
                activity_multiplier = $8,
                bulk_surplus_kcal = $9,
                protein_per_kg = $10,
                program_splits = $11,
                game_state = $12,
                updated_at = NOW()
            WHERE id = 1
            "#,
        )
        .bind(s.start_weight)
        .bind(s.target_weight_min)
        .bind(s.target_weight_max)
        .bind(s.default_rest_seconds)
        .bind(s.height_cm)
        .bind(s.age)
        .bind(s.sex)
        .bind(s.activity_multiplier)
        .bind(s.bulk_surplus_kcal)
        .bind(s.protein_per_kg)
        .bind(if s.program_splits.is_array() {
            s.program_splits
        } else {
            json!([])
        })
        .bind(if s.game_state.is_object() {
            s.game_state
        } else {
            json!({})
        })
        .execute(&mut *tx)
        .await?;
    }

    if let Some(exercises) = payload.exercises {
        let keep_ids: Vec<String> = exercises.iter().map(|e| e.id.clone()).collect();
        sqlx::query("UPDATE exercises SET active = FALSE, updated_at = NOW() WHERE NOT (id = ANY($1))")
            .bind(&keep_ids)
            .execute(&mut *tx)
            .await?;

        for ex in exercises {
            sqlx::query(
                r#"
                INSERT INTO exercises (
                    id, split_key, sort_order, name_en, name_th, muscle_group,
                    metric_type, per_side, target_sets, target_min, target_max,
                    tiers, current_tier_index, notes, video_url, active, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, TRUE, NOW())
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
                    video_url = EXCLUDED.video_url,
                    active = TRUE,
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
            .bind(ex.video_url)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(items) = payload.checklist_items {
        let keep_ids: Vec<String> = items.iter().map(|i| i.id.clone()).collect();
        sqlx::query(
            "UPDATE nutrition_checklist_items SET active = FALSE, updated_at = NOW() WHERE NOT (id = ANY($1))",
        )
        .bind(&keep_ids)
        .execute(&mut *tx)
        .await?;

        for item in items {
            sqlx::query(
                r#"
                INSERT INTO nutrition_checklist_items (id, label, item_type, sort_order, active, updated_at)
                VALUES ($1, $2, $3, $4, $5, NOW())
                ON CONFLICT (id) DO UPDATE SET
                    label = EXCLUDED.label,
                    item_type = EXCLUDED.item_type,
                    sort_order = EXCLUDED.sort_order,
                    active = EXCLUDED.active,
                    updated_at = NOW()
                "#,
            )
            .bind(item.id)
            .bind(item.label)
            .bind(item.item_type)
            .bind(item.sort_order)
            .bind(item.active)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(logs) = payload.workout_logs {
        for log in logs {
            sqlx::query(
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
                "#,
            )
            .bind(log.id)
            .bind(log.workout_date)
            .bind(log.split_key)
            .bind(log.exercise_id)
            .bind(log.tier_index)
            .bind(log.tier_name)
            .bind(json!(log.sets_data))
            .bind(log.fatigue)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(nlogs) = payload.nutrition_logs {
        for nl in nlogs {
            sqlx::query(
                r#"
                INSERT INTO nutrition_logs (
                    log_date, checked_item_ids, gainer_scoops, protein_snacks,
                    estimated_kcal, estimated_protein_g, estimated_carbs_g, estimated_fat_g,
                    ai_entries, ai_tip, updated_at
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
                ON CONFLICT (log_date) DO UPDATE SET
                    checked_item_ids = EXCLUDED.checked_item_ids,
                    gainer_scoops = EXCLUDED.gainer_scoops,
                    protein_snacks = EXCLUDED.protein_snacks,
                    estimated_kcal = EXCLUDED.estimated_kcal,
                    estimated_protein_g = EXCLUDED.estimated_protein_g,
                    estimated_carbs_g = EXCLUDED.estimated_carbs_g,
                    estimated_fat_g = EXCLUDED.estimated_fat_g,
                    ai_entries = EXCLUDED.ai_entries,
                    ai_tip = EXCLUDED.ai_tip,
                    updated_at = NOW()
                "#,
            )
            .bind(nl.log_date)
            .bind(json!(nl.checked_item_ids))
            .bind(nl.gainer_scoops.max(0))
            .bind(nl.protein_snacks)
            .bind(nl.estimated_kcal.max(0))
            .bind(nl.estimated_protein_g.max(0))
            .bind(nl.estimated_carbs_g.max(0))
            .bind(nl.estimated_fat_g.max(0))
            .bind(json!(nl.ai_entries))
            .bind(nl.ai_tip)
            .execute(&mut *tx)
            .await?;
        }
    }

    if let Some(wlogs) = payload.weight_logs {
        for wl in wlogs {
            sqlx::query(
                r#"
                INSERT INTO weight_logs (id, log_date, weight_kg, note, updated_at)
                VALUES ($1, $2, $3, $4, NOW())
                ON CONFLICT (log_date) DO UPDATE SET
                    weight_kg = EXCLUDED.weight_kg,
                    note = EXCLUDED.note,
                    updated_at = NOW()
                "#,
            )
            .bind(wl.id)
            .bind(wl.log_date)
            .bind(wl.weight_kg)
            .bind(wl.note)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    let settings = sqlx::query_as::<_, AppSettings>("SELECT * FROM app_settings WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;

    let exercises = sqlx::query_as::<_, ExerciseRow>(
        "SELECT * FROM exercises WHERE active = TRUE ORDER BY split_key ASC, sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(ExerciseDto::from)
    .collect();

    let checklist_items = sqlx::query_as::<_, NutritionChecklistItem>(
        "SELECT * FROM nutrition_checklist_items WHERE active = TRUE ORDER BY sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let workout_logs = sqlx::query_as::<_, WorkoutLogRow>(
        "SELECT * FROM workout_logs ORDER BY workout_date DESC, completed_at DESC LIMIT 500",
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(WorkoutLogDto::from)
    .collect();

    let nutrition_logs = sqlx::query_as::<_, NutritionLogRow>(
        "SELECT * FROM nutrition_logs ORDER BY log_date DESC LIMIT 180",
    )
    .fetch_all(&state.pool)
    .await?
    .into_iter()
    .map(NutritionLogDto::from)
    .collect();

    let weight_logs =
        sqlx::query_as::<_, WeightLog>("SELECT * FROM weight_logs ORDER BY log_date ASC")
            .fetch_all(&state.pool)
            .await?;

    Ok(Json(SyncResponse {
        settings,
        exercises,
        checklist_items,
        workout_logs,
        nutrition_logs,
        weight_logs,
    }))
}
