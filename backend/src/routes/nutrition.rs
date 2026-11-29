use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{deserialize_rounded_i32, NutritionChecklistItem, NutritionLogDto, NutritionLogRow},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct DateQuery {
    pub date: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct NutritionDayResponse {
    pub items: Vec<NutritionChecklistItem>,
    pub log: NutritionLogDto,
}

pub async fn get_nutrition_day(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<DateQuery>,
) -> Result<Json<NutritionDayResponse>, AppError> {
    let date = query.date.unwrap_or_else(|| Utc::now().date_naive());

    let items = sqlx::query_as::<_, NutritionChecklistItem>(
        "SELECT * FROM nutrition_checklist_items WHERE active = TRUE ORDER BY sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    let row = sqlx::query_as::<_, NutritionLogRow>("SELECT * FROM nutrition_logs WHERE log_date = $1")
        .bind(date)
        .fetch_optional(&state.pool)
        .await?;

    let log = row.map(NutritionLogDto::from).unwrap_or(NutritionLogDto {
        log_date: date,
        checked_item_ids: Vec::new(),
        gainer_scoops: 0,
        protein_snacks: String::new(),
        estimated_kcal: 0,
        estimated_protein_g: 0,
        estimated_carbs_g: 0,
        estimated_fat_g: 0,
        ai_entries: Vec::new(),
        ai_tip: String::new(),
        updated_at: Utc::now(),
    });

    Ok(Json(NutritionDayResponse { items, log }))
}

#[derive(Debug, Deserialize)]
pub struct UpsertNutritionRequest {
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
    pub ai_entries: Vec<crate::models::AiMealItem>,
    #[serde(default)]
    pub ai_tip: String,
}

pub async fn upsert_nutrition_checklist(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpsertNutritionRequest>,
) -> Result<Json<NutritionLogDto>, AppError> {
    let row = sqlx::query_as::<_, NutritionLogRow>(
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
        RETURNING *
        "#,
    )
    .bind(payload.log_date)
    .bind(json!(payload.checked_item_ids))
    .bind(payload.gainer_scoops.max(0))
    .bind(payload.protein_snacks)
    .bind(payload.estimated_kcal.max(0))
    .bind(payload.estimated_protein_g.max(0))
    .bind(payload.estimated_carbs_g.max(0))
    .bind(payload.estimated_fat_g.max(0))
    .bind(json!(payload.ai_entries))
    .bind(payload.ai_tip)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(NutritionLogDto::from(row)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateChecklistItemsRequest {
    pub items: Vec<ChecklistItemInput>,
}

#[derive(Debug, Deserialize)]
pub struct ChecklistItemInput {
    pub id: String,
    pub label: String,
    pub item_type: String,
    pub sort_order: i32,
    pub active: bool,
}

pub async fn update_checklist_items(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateChecklistItemsRequest>,
) -> Result<Json<Vec<NutritionChecklistItem>>, AppError> {
    let keep_ids: Vec<String> = payload.items.iter().map(|i| i.id.clone()).collect();
    sqlx::query(
        "UPDATE nutrition_checklist_items SET active = FALSE, updated_at = NOW() WHERE NOT (id = ANY($1))",
    )
    .bind(&keep_ids)
    .execute(&state.pool)
    .await?;

    for item in payload.items {
        if item.item_type != "boolean" && item.item_type != "scoops" {
            return Err(AppError::BadRequest("Invalid item_type".to_string()));
        }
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
        .execute(&state.pool)
        .await?;
    }

    let items = sqlx::query_as::<_, NutritionChecklistItem>(
        "SELECT * FROM nutrition_checklist_items WHERE active = TRUE ORDER BY sort_order ASC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(items))
}
