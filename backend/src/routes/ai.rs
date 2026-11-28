use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{auth::AuthUser, error::AppError, models::AiMealItem, AppState};

#[derive(Debug, Deserialize)]
pub struct AnalyzeMealRequest {
    pub text: String,
    pub current_weight_kg: Option<f64>,
    pub target_kcal: Option<i32>,
    pub target_protein_g: Option<i32>,
    pub meal_slot_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeMealResponse {
    pub items: Vec<AiMealItem>,
    pub total_kcal: i32,
    pub total_protein_g: i32,
    pub total_carbs_g: i32,
    pub total_fat_g: i32,
    pub matched_checklist_ids: Vec<String>,
    pub gainer_scoops_delta: i32,
    pub bulk_tip: String,
}

#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: Option<GeminiContent>,
}

#[derive(Debug, Deserialize)]
struct GeminiContent {
    parts: Option<Vec<GeminiPart>>,
}

#[derive(Debug, Deserialize)]
struct GeminiPart {
    text: Option<String>,
}

pub async fn analyze_meal(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<AnalyzeMealRequest>,
) -> Result<Json<AnalyzeMealResponse>, AppError> {
    let text = payload.text.trim();
    if text.is_empty() {
        return Err(AppError::BadRequest("กรุณาพิมพ์รายการอาหารที่กิน".to_string()));
    }

    let api_key = state.config.gemini_api_key.as_deref().ok_or_else(|| {
        AppError::BadRequest("ยังไม่ได้ตั้งค่า GEMINI_API_KEY บนเซิร์ฟเวอร์".to_string())
    })?;

    let prompt = build_meal_prompt(
        text,
        payload.current_weight_kg.unwrap_or(45.0),
        payload.target_kcal.unwrap_or(2350),
        payload.target_protein_g.unwrap_or(85),
        payload.meal_slot_hint.as_deref(),
    );

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
        api_key
    );

    let body = json!({
        "contents": [{
            "parts": [{ "text": prompt }]
        }],
        "generationConfig": {
            "temperature": 0.2,
            "responseMimeType": "application/json"
        }
    });

    let client = reqwest::Client::new();
    let res = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Gemini request failed: {e}")))?;

    if !res.status().is_success() {
        let status = res.status();
        let err_txt = res.text().await.unwrap_or_default();
        tracing::error!("Gemini API error {}: {}", status, err_txt);
        return Err(AppError::Internal(format!("Gemini API error ({status})")));
    }

    let parsed: GeminiResponse = res
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse Gemini envelope: {e}")))?;

    let raw_text = parsed
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content)
        .and_then(|c| c.parts)
        .and_then(|p| p.into_iter().next())
        .and_then(|p| p.text)
        .ok_or_else(|| AppError::Internal("Empty response from Gemini".to_string()))?;

    let result = parse_meal_json(&raw_text)
        .map_err(|e| AppError::Internal(format!("Invalid JSON from Gemini: {e}")))?;

    Ok(Json(result))
}

pub fn build_meal_prompt(
    text: &str,
    weight_kg: f64,
    target_kcal: i32,
    target_protein_g: i32,
    slot_hint: Option<&str>,
) -> String {
    let slot = slot_hint.unwrap_or("auto");
    format!(
        r#"คุณคือโภชนากรสายเพิ่มกล้ามเนื้อและเพิ่มน้ำหนัก (Clean Bulk) สำหรับคนไทย
จงวิเคราะห์รายการอาหารที่ผู้ใช้พิมพ์แล้วตอบเป็น JSON เท่านั้น

ข้อมูลผู้ใช้: น้ำหนัก {weight_kg:.1} กก., เป้าหมายวันละ ~{target_kcal} kcal, โปรตีน ~{target_protein_g}g
บริบทมื้ออาหาร (ถ้ามี): {slot}
รายการที่ผู้ใช้พิมพ์: "{text}"

หมายเหตุ:
- ถ้ามีการพูดถึงเกนเนอร์ / BAAM MASS SOY XXXXL / mass gainer ให้ประมาณ ~550 kcal, โปรตีน 23g, คาร์บ 105g, ไขมัน 3g ต่อ 1 สกู๊ป (ถ้าไม่ระบุจำนวนสกู๊ปให้ถือว่า 2 สกู๊ปถ้าเขียนว่า 1 แก้ว/เซิร์ฟ หรือ 1 สกู๊ปถ้าเขียน 1 ช้อน/สกู๊ป)
- `matched_checklist_ids` เลือกได้จาก: "meal_breakfast", "meal_lunch", "meal_dinner", "gainer"
- `bulk_tip` ให้คำแนะนำสั้นๆ 1 ประโยคภาษาไทยที่เป็นมิตรและช่วยสายเพิ่มน้ำหนัก

ตอบเป็น JSON รูปแบบนี้เป๊ะๆ:
{{
  "items": [{{"name": "ชื่ออาหาร", "kcal": 500, "protein_g": 20, "carbs_g": 65, "fat_g": 15}}],
  "total_kcal": 500,
  "total_protein_g": 20,
  "total_carbs_g": 65,
  "total_fat_g": 15,
  "matched_checklist_ids": ["meal_lunch"],
  "gainer_scoops_delta": 0,
  "bulk_tip": "คำแนะนำสั้นๆ"
}}"#
    )
}

pub fn parse_meal_json(raw: &str) -> Result<AnalyzeMealResponse, serde_json::Error> {
    let cleaned = raw
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    serde_json::from_str::<AnalyzeMealResponse>(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fenced_or_plain_gemini_json() {
        let sample = r#"```json
        {
          "items": [{"name": "ข้าวมันไก่", "kcal": 620, "protein_g": 24, "carbs_g": 72, "fat_g": 22}],
          "total_kcal": 620,
          "total_protein_g": 24,
          "total_carbs_g": 72,
          "total_fat_g": 22,
          "matched_checklist_ids": ["meal_lunch"],
          "gainer_scoops_delta": 0,
          "bulk_tip": "เพิ่มไข่ต้มอีก 1 ฟองจะช่วยเติมโปรตีนได้ดีมาก"
        }
        ```"#;

        let parsed = parse_meal_json(sample).expect("parse meal json");
        assert_eq!(parsed.total_kcal, 620);
        assert_eq!(parsed.total_protein_g, 24);
        assert_eq!(parsed.matched_checklist_ids, vec!["meal_lunch"]);
    }
}
