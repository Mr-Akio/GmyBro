use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{auth::AuthUser, error::AppError, models::AiMealItem, AppState};

#[derive(Debug, Deserialize)]
pub struct AnalyzeMealRequest {
    #[serde(default)]
    pub text: String,
    pub image_base64: Option<String>,
    pub image_mime_type: Option<String>,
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
    let image_b64 = payload
        .image_base64
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if text.is_empty() && image_b64.is_none() {
        return Err(AppError::BadRequest(
            "กรุณาพิมพ์รายการอาหารหรือแนบรูปอาหาร".to_string(),
        ));
    }

    if let Some(b64) = image_b64 {
        if b64.len() > 5_500_000 {
            return Err(AppError::BadRequest("ไฟล์รูปภาพใหญ่เกินไป".to_string()));
        }
    }

    let image_mime = payload
        .image_mime_type
        .as_deref()
        .map(str::trim)
        .filter(|m| m.starts_with("image/"))
        .unwrap_or("image/jpeg");

    let api_key = state.config.gemini_api_key.as_deref().ok_or_else(|| {
        AppError::BadRequest("ยังไม่ได้ตั้งค่า GEMINI_API_KEY บนเซิร์ฟเวอร์".to_string())
    })?;

    let prompt = build_meal_prompt(
        text,
        image_b64.is_some(),
        payload.current_weight_kg.unwrap_or(45.0),
        payload.target_kcal.unwrap_or(2350),
        payload.target_protein_g.unwrap_or(85),
        payload.meal_slot_hint.as_deref(),
    );

    let parts = build_gemini_parts(&prompt, image_b64, image_mime);
    let client = reqwest::Client::new();
    let raw_text = call_gemini_with_fallback(&client, api_key, parts).await?;

    let result = parse_meal_json(&raw_text)
        .map_err(|e| AppError::Internal(format!("Invalid JSON from Gemini: {e}")))?;

    Ok(Json(result))
}

pub fn build_gemini_parts(
    prompt: &str,
    image_base64: Option<&str>,
    image_mime_type: &str,
) -> Vec<serde_json::Value> {
    let mut parts = vec![json!({ "text": prompt })];
    if let Some(b64) = image_base64 {
        parts.push(json!({
            "inline_data": {
                "mime_type": image_mime_type,
                "data": b64
            }
        }));
    }
    parts
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelsListResponse {
    models: Option<Vec<ModelEntry>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelEntry {
    name: String,
    supported_generation_methods: Option<Vec<String>>,
}

async fn call_gemini_with_fallback(
    client: &reqwest::Client,
    api_key: &str,
    parts: Vec<serde_json::Value>,
) -> Result<String, AppError> {
    let body = json!({
        "contents": [{
            "parts": parts
        }],
        "generationConfig": {
            "temperature": 0.2,
            "responseMimeType": "application/json"
        }
    });

    // Prefer 500-RPD Flash Lite models first for speed, reliability, and high free quota;
    // fall back to other active Flash models discovered via /v1beta/models.
    let mut candidates: Vec<String> = vec![
        "gemini-3.5-flash-lite".to_string(),
        "gemini-3.1-flash-lite".to_string(),
        "gemini-flash-lite-latest".to_string(),
        "gemini-flash-latest".to_string(),
    ];

    for model in &candidates {
        match try_generate_with_retry(client, api_key, model, &body).await {
            Ok(text) => return Ok(text),
            Err(TryError::NotFound) | Err(TryError::Overloaded) => continue,
            Err(TryError::Other(err)) => return Err(err),
        }
    }

    let discovered = discover_flash_models(client, api_key).await?;
    candidates.clear();
    for m in discovered {
        if !candidates.contains(&m) {
            candidates.push(m);
        }
    }

    for model in &candidates {
        match try_generate_with_retry(client, api_key, model, &body).await {
            Ok(text) => return Ok(text),
            Err(TryError::NotFound) | Err(TryError::Overloaded) => continue,
            Err(TryError::Other(err)) => return Err(err),
        }
    }

    Err(AppError::Internal(
        "Gemini กำลังโหลดหนักชั่วคราว (503) กรุณาลองกดใหม่อีกครั้ง".to_string(),
    ))
}

enum TryError {
    NotFound,
    Overloaded,
    Other(AppError),
}

async fn try_generate_with_retry(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    body: &serde_json::Value,
) -> Result<String, TryError> {
    match try_generate(client, api_key, model, body).await {
        Err(TryError::Overloaded) => {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            try_generate(client, api_key, model, body).await
        }
        other => other,
    }
}

async fn try_generate(
    client: &reqwest::Client,
    api_key: &str,
    model: &str,
    body: &serde_json::Value,
) -> Result<String, TryError> {
    let clean_model = model.strip_prefix("models/").unwrap_or(model);
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        clean_model, api_key
    );

    let res = client
        .post(&url)
        .json(body)
        .send()
        .await
        .map_err(|e| TryError::Other(AppError::Internal(format!("Gemini request failed: {e}"))))?;

    let status = res.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        tracing::warn!("Gemini model '{}' returned 404, skipping immediately", clean_model);
        return Err(TryError::NotFound);
    }
    if status == reqwest::StatusCode::SERVICE_UNAVAILABLE
        || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        tracing::warn!(
            "Gemini model '{}' returned {}, trying next fallback",
            clean_model,
            status
        );
        return Err(TryError::Overloaded);
    }

    if !status.is_success() {
        let err_txt = res.text().await.unwrap_or_default();
        tracing::error!("Gemini API error {}: {}", status, err_txt);
        return Err(TryError::Other(AppError::Internal(format!(
            "Gemini API error ({status})"
        ))));
    }

    let parsed: GeminiResponse = res.json().await.map_err(|e| {
        TryError::Other(AppError::Internal(format!(
            "Failed to parse Gemini envelope: {e}"
        )))
    })?;

    parsed
        .candidates
        .and_then(|c| c.into_iter().next())
        .and_then(|c| c.content)
        .and_then(|c| c.parts)
        .and_then(|p| p.into_iter().next())
        .and_then(|p| p.text)
        .ok_or_else(|| TryError::Other(AppError::Internal("Empty response from Gemini".to_string())))
}

async fn discover_flash_models(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<Vec<String>, AppError> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models?key={}",
        api_key
    );
    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list Gemini models: {e}")))?;

    if !res.status().is_success() {
        let status = res.status();
        let err_txt = res.text().await.unwrap_or_default();
        tracing::error!("Gemini ListModels error {}: {}", status, err_txt);
        return Err(AppError::Internal(format!(
            "Gemini ListModels failed ({status})"
        )));
    }

    let list: ModelsListResponse = res
        .json()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to parse models list: {e}")))?;

    let mut flash_models: Vec<String> = list
        .models
        .unwrap_or_default()
        .into_iter()
        .filter(|m| {
            let supports_gen = m
                .supported_generation_methods
                .as_ref()
                .map(|methods| methods.iter().any(|x| x == "generateContent"))
                .unwrap_or(false);
            let n = m.name.to_lowercase();
            supports_gen
                && n.contains("flash")
                && !n.contains("image")
                && !n.contains("tts")
                && !n.contains("audio")
                && !n.contains("thinking")
        })
        .map(|m| m.name)
        .collect();

    // Prefer Flash Lite models (500 RPD free quota) sorted newest first, then other Flash models.
    flash_models.sort_by(|a, b| {
        let a_lite = a.to_lowercase().contains("lite");
        let b_lite = b.to_lowercase().contains("lite");
        b_lite.cmp(&a_lite).then_with(|| b.cmp(a))
    });
    Ok(flash_models)
}

pub fn build_meal_prompt(
    text: &str,
    has_image: bool,
    weight_kg: f64,
    target_kcal: i32,
    target_protein_g: i32,
    slot_hint: Option<&str>,
) -> String {
    let slot = slot_hint.unwrap_or("auto");
    let source_desc = if has_image && text.is_empty() {
        "วิเคราะห์อาหารและปริมาณจากรูปภาพที่แนบมา".to_string()
    } else if has_image {
        format!("วิเคราะห์อาหารจากรูปภาพที่แนบมา พร้อมข้อมูลเพิ่มเติมจากผู้ใช้: \"{text}\"")
    } else {
        format!("รายการที่ผู้ใช้พิมพ์: \"{text}\"")
    };

    format!(
        r#"คุณคือโภชนากรสายเพิ่มกล้ามเนื้อและเพิ่มน้ำหนัก (Clean Bulk) สำหรับคนไทย
จงวิเคราะห์รายการอาหารและกะปริมาณเป็นส่วนย่อยๆ แล้วตอบเป็น JSON เท่านั้น

ข้อมูลผู้ใช้: น้ำหนัก {weight_kg:.1} กก., เป้าหมายวันละ ~{target_kcal} kcal, โปรตีน ~{target_protein_g}g
บริบทมื้ออาหาร (ถ้ามี): {slot}
{source_desc}

หมายเหตุ:
- ถ้ามีรูปภาพ ให้แยกแต่ละอย่างที่เห็นในจาน/แก้วพร้อมปริมาณคร่าวๆ ในชื่อ (เช่น "ข้าวสวย ~1.5 ทัพพี", "ไก่ย่าง ~120g")
- ถ้ามีการพูดถึงหรือเห็นเกนเนอร์ / BAAM MASS SOY XXXXL / mass gainer ให้ประมาณ ~550 kcal, โปรตีน 23g, คาร์บ 105g, ไขมัน 3g ต่อ 1 สกู๊ป (ถ้าไม่ระบุจำนวนสกู๊ปให้ถือว่า 2 สกู๊ปถ้าเขียนว่า 1 แก้ว/เซิร์ฟ หรือ 1 สกู๊ปถ้าเขียน 1 ช้อน/สกู๊ป)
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

    #[test]
    fn builds_multimodal_parts_with_optional_image() {
        let text_only = build_gemini_parts("prompt", None, "image/jpeg");
        assert_eq!(text_only.len(), 1);

        let with_img = build_gemini_parts("prompt", Some("abcd"), "image/jpeg");
        assert_eq!(with_img.len(), 2);
        assert_eq!(with_img[1]["inline_data"]["mime_type"], "image/jpeg");
        assert_eq!(with_img[1]["inline_data"]["data"], "abcd");
    }
}
