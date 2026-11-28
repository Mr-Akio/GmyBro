use axum::{
    extract::{Query, State},
    Json,
};
use chrono::{Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{split_for_date, NutritionLogRow, WorkoutLogRow},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct HeatmapQuery {
    pub days: Option<i64>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct HeatmapDay {
    pub date: NaiveDate,
    pub level: u8,
    pub workout_count: usize,
    pub nutrition_checked: usize,
    pub nutrition_total: usize,
    pub gainer_scoops: i32,
}

#[derive(Debug, Serialize)]
pub struct HeatmapResponse {
    pub days: Vec<HeatmapDay>,
    pub current_streak: i32,
    pub total_workouts: i64,
}

/// Computes 0..=4 intensity level for a day:
/// - 0: nothing logged
/// - 1: partial nutrition or partial workout
/// - 2: nutrition complete (without workout) or workout logged (without nutrition)
/// - 3: workout logged + partial nutrition
/// - 4: workout logged + full nutrition (or scheduled rest day with full nutrition + gainer)
pub fn compute_day_level(
    date: NaiveDate,
    workout_count: usize,
    nutrition_checked: usize,
    nutrition_total: usize,
    gainer_scoops: i32,
) -> u8 {
    let has_workout = workout_count > 0;
    let nutrition_done = nutrition_total > 0 && nutrition_checked >= nutrition_total;
    let has_any_nutrition = nutrition_checked > 0 || gainer_scoops > 0;
    let is_rest = split_for_date(date) == "rest";

    if has_workout && nutrition_done {
        4
    } else if has_workout && has_any_nutrition {
        3
    } else if has_workout {
        2
    } else if is_rest && nutrition_done && gainer_scoops > 0 {
        4
    } else if nutrition_done {
        2
    } else if has_any_nutrition {
        1
    } else {
        0
    }
}

pub async fn get_heatmap(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<HeatmapQuery>,
) -> Result<Json<HeatmapResponse>, AppError> {
    let span = query.days.unwrap_or(112).clamp(7, 365);
    let end_date = query.end_date.unwrap_or_else(|| Utc::now().date_naive());
    let start_date = end_date - Duration::days(span - 1);

    let (checklist_total_i64,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM nutrition_checklist_items WHERE active = TRUE",
    )
    .fetch_one(&state.pool)
    .await?;
    let nutrition_total = checklist_total_i64.max(1) as usize;

    let workout_rows = sqlx::query_as::<_, WorkoutLogRow>(
        "SELECT * FROM workout_logs WHERE workout_date >= $1 AND workout_date <= $2",
    )
    .bind(start_date)
    .bind(end_date)
    .fetch_all(&state.pool)
    .await?;

    let mut workout_counts: HashMap<NaiveDate, usize> = HashMap::new();
    for row in workout_rows {
        *workout_counts.entry(row.workout_date).or_insert(0) += 1;
    }

    let nutrition_rows = sqlx::query_as::<_, NutritionLogRow>(
        "SELECT * FROM nutrition_logs WHERE log_date >= $1 AND log_date <= $2",
    )
    .bind(start_date)
    .bind(end_date)
    .fetch_all(&state.pool)
    .await?;

    let mut nutrition_map: HashMap<NaiveDate, (usize, i32)> = HashMap::new();
    for row in nutrition_rows {
        let checked = serde_json::from_value::<Vec<String>>(row.checked_item_ids)
            .map(|v| v.len())
            .unwrap_or(0);
        nutrition_map.insert(row.log_date, (checked, row.gainer_scoops));
    }

    let mut days = Vec::with_capacity(span as usize);
    for offset in 0..span {
        let d = start_date + Duration::days(offset);
        let w_count = *workout_counts.get(&d).unwrap_or(&0);
        let (n_checked, scoops) = nutrition_map.get(&d).copied().unwrap_or((0, 0));
        let level = compute_day_level(d, w_count, n_checked, nutrition_total, scoops);
        days.push(HeatmapDay {
            date: d,
            level,
            workout_count: w_count,
            nutrition_checked: n_checked,
            nutrition_total,
            gainer_scoops: scoops,
        });
    }

    let mut streak = 0;
    for day in days.iter().rev() {
        if day.level > 0 {
            streak += 1;
        } else if day.date < end_date {
            break;
        }
    }

    let (total_workouts,): (i64,) =
        sqlx::query_as("SELECT COUNT(DISTINCT (workout_date, split_key)) FROM workout_logs")
            .fetch_one(&state.pool)
            .await?;

    Ok(Json(HeatmapResponse {
        days,
        current_streak: streak,
        total_workouts,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heatmap_level_progression_works() {
        let mon = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        let wed = mon + Duration::days(2); // rest day

        assert_eq!(compute_day_level(mon, 0, 0, 4, 0), 0);
        assert_eq!(compute_day_level(mon, 0, 2, 4, 0), 1);
        assert_eq!(compute_day_level(mon, 4, 0, 4, 0), 2);
        assert_eq!(compute_day_level(mon, 4, 2, 4, 1), 3);
        assert_eq!(compute_day_level(mon, 4, 4, 4, 1), 4);
        assert_eq!(compute_day_level(wed, 0, 4, 4, 1), 4);
    }
}
