use chrono::{DateTime, Datelike, NaiveDate, Utc, Weekday};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sqlx::FromRow;

/// Deserializes numeric JSON values (integers, floats, numeric strings, or null)
/// into a rounded `i32` so minor fractional estimates from AI models do not fail parsing.
pub fn deserialize_rounded_i32<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::Null => Ok(0),
        Value::Number(num) => {
            if let Some(i) = num.as_i64() {
                return i32::try_from(i)
                    .map_err(|_| serde::de::Error::custom(format!("integer out of i32 range: {i}")));
            }
            if let Some(f) = num.as_f64() {
                if !f.is_finite() {
                    return Err(serde::de::Error::custom("non-finite float for i32"));
                }
                let rounded = f.round();
                if rounded < i32::MIN as f64 || rounded > i32::MAX as f64 {
                    return Err(serde::de::Error::custom(format!("float out of i32 range: {f}")));
                }
                return Ok(rounded as i32);
            }
            Err(serde::de::Error::custom(format!("invalid number for i32: {num}")))
        }
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Ok(0);
            }
            let parsed = trimmed
                .parse::<f64>()
                .map_err(|e| serde::de::Error::custom(format!("invalid numeric string `{trimmed}`: {e}")))?;
            if !parsed.is_finite() {
                return Err(serde::de::Error::custom("non-finite numeric string for i32"));
            }
            Ok(parsed.round() as i32)
        }
        other => Err(serde::de::Error::custom(format!("expected number or numeric string for i32, got {other}"))),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramSplit {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub duration: String,
    pub weekdays: Vec<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AppSettings {
    pub id: i32,
    pub start_weight: f64,
    pub target_weight_min: f64,
    pub target_weight_max: f64,
    pub default_rest_seconds: i32,
    pub height_cm: f64,
    pub age: i32,
    pub sex: String,
    pub activity_multiplier: f64,
    pub bulk_surplus_kcal: i32,
    pub protein_per_kg: f64,
    pub program_splits: serde_json::Value,
    #[serde(default)]
    pub game_state: serde_json::Value,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetLogEntry {
    pub set_number: i32,
    pub value: i32,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ExerciseRow {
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
    pub tiers: serde_json::Value,
    pub current_tier_index: i32,
    pub notes: String,
    #[serde(default)]
    pub video_url: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExerciseDto {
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
    #[serde(default)]
    pub video_url: String,
    pub updated_at: DateTime<Utc>,
}

impl From<ExerciseRow> for ExerciseDto {
    fn from(r: ExerciseRow) -> Self {
        let tiers = serde_json::from_value::<Vec<String>>(r.tiers).unwrap_or_default();
        Self {
            id: r.id,
            split_key: r.split_key,
            sort_order: r.sort_order,
            name_en: r.name_en,
            name_th: r.name_th,
            muscle_group: r.muscle_group,
            metric_type: r.metric_type,
            per_side: r.per_side,
            target_sets: r.target_sets,
            target_min: r.target_min,
            target_max: r.target_max,
            tiers,
            current_tier_index: r.current_tier_index,
            notes: r.notes,
            video_url: r.video_url,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WorkoutLogRow {
    pub id: String,
    pub workout_date: NaiveDate,
    pub split_key: String,
    pub exercise_id: String,
    pub tier_index: i32,
    pub tier_name: String,
    pub sets_data: serde_json::Value,
    pub fatigue: String,
    pub completed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkoutLogDto {
    pub id: String,
    pub workout_date: NaiveDate,
    pub split_key: String,
    pub exercise_id: String,
    pub tier_index: i32,
    pub tier_name: String,
    pub sets_data: Vec<SetLogEntry>,
    pub fatigue: String,
    pub completed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<WorkoutLogRow> for WorkoutLogDto {
    fn from(r: WorkoutLogRow) -> Self {
        let sets_data = serde_json::from_value::<Vec<SetLogEntry>>(r.sets_data).unwrap_or_default();
        Self {
            id: r.id,
            workout_date: r.workout_date,
            split_key: r.split_key,
            exercise_id: r.exercise_id,
            tier_index: r.tier_index,
            tier_name: r.tier_name,
            sets_data,
            fatigue: r.fatigue,
            completed_at: r.completed_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct NutritionChecklistItem {
    pub id: String,
    pub label: String,
    pub item_type: String,
    pub sort_order: i32,
    pub active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiMealItem {
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub kcal: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub protein_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub carbs_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub fat_g: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct NutritionLogRow {
    pub log_date: NaiveDate,
    pub checked_item_ids: serde_json::Value,
    pub gainer_scoops: i32,
    pub protein_snacks: String,
    pub estimated_kcal: i32,
    pub estimated_protein_g: i32,
    pub estimated_carbs_g: i32,
    pub estimated_fat_g: i32,
    pub ai_entries: serde_json::Value,
    pub ai_tip: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NutritionLogDto {
    pub log_date: NaiveDate,
    pub checked_item_ids: Vec<String>,
    pub gainer_scoops: i32,
    pub protein_snacks: String,
    pub estimated_kcal: i32,
    pub estimated_protein_g: i32,
    pub estimated_carbs_g: i32,
    pub estimated_fat_g: i32,
    pub ai_entries: Vec<AiMealItem>,
    pub ai_tip: String,
    pub updated_at: DateTime<Utc>,
}

impl From<NutritionLogRow> for NutritionLogDto {
    fn from(r: NutritionLogRow) -> Self {
        let checked_item_ids =
            serde_json::from_value::<Vec<String>>(r.checked_item_ids).unwrap_or_default();
        let ai_entries =
            serde_json::from_value::<Vec<AiMealItem>>(r.ai_entries).unwrap_or_default();
        Self {
            log_date: r.log_date,
            checked_item_ids,
            gainer_scoops: r.gainer_scoops,
            protein_snacks: r.protein_snacks,
            estimated_kcal: r.estimated_kcal,
            estimated_protein_g: r.estimated_protein_g,
            estimated_carbs_g: r.estimated_carbs_g,
            estimated_fat_g: r.estimated_fat_g,
            ai_entries,
            ai_tip: r.ai_tip,
            updated_at: r.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WeightLog {
    pub id: String,
    pub log_date: NaiveDate,
    pub weight_kg: f64,
    pub note: String,
    pub updated_at: DateTime<Utc>,
}

/// Maps weekday to the 4-day GmyBro split schedule:
/// Mon: upper_a, Tue: lower_a, Wed: rest, Thu: upper_b, Fri: lower_b, Sat-Sun: rest
pub fn split_for_date(date: NaiveDate) -> &'static str {
    match date.weekday() {
        Weekday::Mon => "upper_a",
        Weekday::Tue => "lower_a",
        Weekday::Wed => "rest",
        Weekday::Thu => "upper_b",
        Weekday::Fri => "lower_b",
        Weekday::Sat | Weekday::Sun => "rest",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_split_mapping_matches_schedule() {
        // 2026-11-30 is Monday
        let mon = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        assert_eq!(split_for_date(mon), "upper_a");
        assert_eq!(split_for_date(mon.succ_opt().unwrap()), "lower_a");
        assert_eq!(split_for_date(mon + chrono::Duration::days(2)), "rest");
        assert_eq!(split_for_date(mon + chrono::Duration::days(3)), "upper_b");
        assert_eq!(split_for_date(mon + chrono::Duration::days(4)), "lower_b");
        assert_eq!(split_for_date(mon + chrono::Duration::days(5)), "rest");
        assert_eq!(split_for_date(mon + chrono::Duration::days(6)), "rest");
    }
}
