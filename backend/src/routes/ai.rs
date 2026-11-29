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
    let raw_text = call_gemini_with_fallback(&client, api_key, parts, true).await?;

    let result = parse_meal_json(&raw_text)
        .map_err(|e| AppError::Internal(format!("Invalid JSON from Gemini: {e}")))?;

    Ok(Json(result))
}

#[derive(Debug, Deserialize)]
pub struct RecommendPlanRequest {
    pub weight_kg: f64,
    pub height_cm: f64,
    pub age: i32,
    pub sex: String,
    pub goal: String,     // "bulk_muscle" | "weight_gain" | "recomp"
    pub location: String, // "home_bodyweight" | "home_dumbbells" | "gym"
    #[serde(default)]
    pub days_per_week: i32,
    #[serde(default)]
    pub minutes_per_session: i32,
    #[serde(default)]
    pub focus_area: String,
    #[serde(default)]
    pub extra_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedExercise {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendPlanResponse {
    pub model_used: String,
    pub grounded_with_search: bool,
    pub coach_summary: String,
    pub science_takeaways: Vec<String>,
    pub nutrition_plan: NutritionRecommendation,
    pub settings_patch: RecommendedSettingsPatch,
    pub exercises: Vec<RecommendedExercise>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NutritionRecommendation {
    pub daily_kcal: i32,
    pub protein_g: i32,
    pub carbs_g: i32,
    pub fat_g: i32,
    pub surplus_kcal: i32,
    pub meal_advice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedSettingsPatch {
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
}

pub async fn recommend_plan(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<RecommendPlanRequest>,
) -> Result<Json<RecommendPlanResponse>, AppError> {
    let api_key = state.config.gemini_api_key.as_deref().ok_or_else(|| {
        AppError::BadRequest("ยังไม่ได้ตั้งค่า GEMINI_API_KEY บนเซิร์ฟเวอร์".to_string())
    })?;

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    // Step 1: Ground in real sports-science / nutrition studies via Google Search tool (Gemini 2.5)
    let (research_notes, used_search) = fetch_research_grounding(&client, api_key, &payload).await;

    // Step 2: Synthesize & filter clean Thai plan using Gemini 3.8 Flash (20 RPD smart tier)
    let prompt = build_plan_prompt(&payload, &research_notes);
    let raw_text = call_gemini_with_fallback(
        &client,
        api_key,
        vec![json!({ "text": prompt })],
        false,
    )
    .await?;

    let mut plan = parse_plan_json(&raw_text)
        .map_err(|e| AppError::Internal(format!("Invalid plan JSON from Gemini: {e}")))?;

    plan.grounded_with_search = used_search;
    if plan.model_used.trim().is_empty() {
        plan.model_used = "Gemini 3.8 Flash".to_string();
    }

    // Sanitize exercise fields so they always match DB constraints
    for (idx, ex) in plan.exercises.iter_mut().enumerate() {
        if !matches!(
            ex.split_key.as_str(),
            "upper_a" | "lower_a" | "upper_b" | "lower_b"
        ) {
            ex.split_key = match idx % 4 {
                0 => "upper_a",
                1 => "lower_a",
                2 => "upper_b",
                _ => "lower_b",
            }
            .to_string();
        }
        if ex.metric_type != "reps" && ex.metric_type != "hold_seconds" {
            ex.metric_type = "reps".to_string();
        }
        if ex.tiers.is_empty() {
            ex.tiers = vec![ex.name_en.clone()];
        }
        ex.current_tier_index = ex
            .current_tier_index
            .clamp(0, (ex.tiers.len() as i32) - 1);
        ex.target_sets = ex.target_sets.clamp(1, 8);
        ex.target_min = ex.target_min.max(1);
        ex.target_max = ex.target_max.max(ex.target_min);
    }

    Ok(Json(plan))
}

async fn fetch_research_grounding(
    client: &reqwest::Client,
    api_key: &str,
    req: &RecommendPlanRequest,
) -> (String, bool) {
    let query = format!(
        "Summarize peer-reviewed sports science & nutrition guidelines (ISSN, ACSM, Schoenfeld, Morton, Iraki) for: goal={}, training_location={}, sex={}, weight={}kg, height={}cm, days_per_week={}. Include exact protein g/kg range, caloric surplus range, weekly hypertrophy sets per muscle group, rest intervals, and eccentric tempo findings. Keep concise.",
        req.goal, req.location, req.sex, req.weight_kg, req.height_cm, req.days_per_week
    );

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
        api_key
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": query }] }],
        "tools": [{ "google_search": {} }],
        "generationConfig": { "temperature": 0.1 }
    });

    if let Ok(res) = client.post(&url).json(&body).send().await {
        if res.status().is_success() {
            if let Ok(parsed) = res.json::<GeminiResponse>().await {
                if let Some(txt) = parsed
                    .candidates
                    .and_then(|c| c.into_iter().next())
                    .and_then(|c| c.content)
                    .and_then(|c| c.parts)
                    .and_then(|p| p.into_iter().next())
                    .and_then(|p| p.text)
                {
                    if !txt.trim().is_empty() {
                        return (txt, true);
                    }
                }
            }
        }
    }

    // Verified peer-reviewed fallback consensus if search quota/network is busy
    (
        "Verified Sports Science Consensus: \
        1) Protein: Morton et al. (2018, Br J Sports Med) & ISSN Position Stand (Jäger et al., 2017) support 1.6-2.2 g/kg/day for maximizing lean mass accrual. \
        2) Caloric Surplus: Iraki et al. (2019, Sports) recommend +300 to +500 kcal/day (~10-20% surplus) for lean muscle gain (~0.25-0.5 kg/week) while minimizing fat gain. \
        3) Hypertrophy Volume & Reps: Schoenfeld et al. (2017, J Sports Sci) support 10-20 sets/muscle/week across 6-20+ reps taken close to failure (1-3 RIR). \
        4) Rest Intervals: Schoenfeld et al. (2016) show 90-120s+ rest supports superior strength & hypertrophy vs 60s on multi-joint exercises."
            .to_string(),
        false,
    )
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
    prefer_lite: bool,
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

    let mut candidates: Vec<String> = if prefer_lite {
        vec![
            "gemini-3.5-flash-lite".to_string(),
            "gemini-3.1-flash-lite".to_string(),
            "gemini-flash-lite-latest".to_string(),
            "gemini-flash-latest".to_string(),
        ]
    } else {
        vec![
            "gemini-3.8-flash".to_string(),
            "gemini-flash-latest".to_string(),
            "gemini-3.6-flash".to_string(),
            "gemini-3-flash".to_string(),
        ]
    };

    for model in &candidates {
        match try_generate_with_retry(client, api_key, model, &body).await {
            Ok(text) => return Ok(text),
            Err(TryError::NotFound) | Err(TryError::Overloaded) => continue,
            Err(TryError::Other(err)) => return Err(err),
        }
    }

    let discovered = discover_flash_models(client, api_key, prefer_lite).await?;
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
    prefer_lite: bool,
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

    flash_models.sort_by(|a, b| {
        let a_lite = a.to_lowercase().contains("lite");
        let b_lite = b.to_lowercase().contains("lite");
        if prefer_lite {
            b_lite.cmp(&a_lite).then_with(|| b.cmp(a))
        } else {
            a_lite.cmp(&b_lite).then_with(|| b.cmp(a))
        }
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
    let cleaned = strip_json_fence(raw);
    serde_json::from_str::<AnalyzeMealResponse>(cleaned)
}

pub fn parse_plan_json(raw: &str) -> Result<RecommendPlanResponse, serde_json::Error> {
    let cleaned = strip_json_fence(raw);
    serde_json::from_str::<RecommendPlanResponse>(cleaned)
}

fn strip_json_fence(raw: &str) -> &str {
    raw.trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim()
}

pub fn build_plan_prompt(req: &RecommendPlanRequest, research_notes: &str) -> String {
    let days = if req.days_per_week <= 0 { 4 } else { req.days_per_week };
    let mins = if req.minutes_per_session <= 0 { 30 } else { req.minutes_per_session };
    let focus = if req.focus_area.trim().is_empty() {
        "สมส่วนทั้งตัว"
    } else {
        req.focus_area.trim()
    };
    let extra = if req.extra_note.trim().is_empty() {
        "-"
    } else {
        req.extra_note.trim()
    };

    format!(
        r#"คุณคือโค้ชวิทยาศาสตร์การกีฬาและโภชนาการ (Evidence-Based Coach)
จงออกแบบตารางฝึกและแผนโภชนาการเฉพาะบุคคล โดยยึดตามข้อมูลงานวิจัยจริงด้านล่างนี้เท่านั้น (ห้ามกุชื่องานวิจัยหรือตัวเลขลอยๆ)
และกรองคำอธิบายให้กระชับ อ่านง่าย ใช้งานได้จริงสำหรับผู้ใช้ (ไม่ต้องใส่ URL หรือศัพท์วิชาการรกหน้าจอ)

ข้อมูลผู้ใช้:
- น้ำหนัก: {w:.1} กก. | ส่วนสูง: {h:.0} ซม. | อายุ: {age} ปี | เพศ: {sex}
- เป้าหมาย: {goal} (bulk_muscle = เพิ่มน้ำหนัก+สร้างกล้าม, weight_gain = เน้นเพิ่มน้ำหนัก, recomp = ฟิตกระชับ+สร้างกล้าม)
- สถานที่ & อุปกรณ์: {loc} (home_bodyweight = ที่บ้านตัวเปล่า/เป้/เตียง/ขอบประตู, home_dumbbells = ที่บ้านมีดัมเบล/บาร์โหน, gym = ยิมอุปกรณ์ครบ)
- ความถี่: {days} วัน/สัปดาห์ | เวลาต่อครั้ง: ~{mins} นาที | จุดที่อยากเน้น: {focus}
- โน้ตเพิ่มเติม: {extra}

หลักฐานงานวิจัยที่ค้นคว้ามา:
{research_notes}

ข้อกำหนดโครงสร้างตาราง:
- ใช้ `split_key` จาก 4 ค่านี้เท่านั้น: "upper_a", "lower_a", "upper_b", "lower_b" (ถ้าเล่น 3 วัน ให้กระจายใส่ upper_a, lower_a, upper_b; ถ้าเล่น 4-5 วัน ให้กระจายครบทั้ง 4 วัน)
- แต่ละวันมี 3-5 ท่าที่เหมาะกับสถานที่จริง (เช่น ถ้าที่บ้านตัวเปล่า ห้ามสั่งท่าบาร์เบล/เคเบิลยิม; ถ้าที่ยิมให้ใช้ท่าบาร์เบล/ดัมเบล/เครื่องยิมที่เหมาะสม)
- ทุกท่าต้องมี `tiers` 3 ระดับ (จากง่ายไปยาก) และตั้ง `current_tier_index` ให้เหมาะกับผู้เริ่มต้น/ระดับกลาง (0 หรือ 1)
- `metric_type` เป็น "reps" หรือ "hold_seconds" เท่านั้น
- `id` เป็น slug ภาษาอังกฤษตัวเล็กสั้นๆ ไม่ซ้ำกัน เช่น "bench_press", "pushups"

ตอบเป็น JSON รูปแบบนี้เป๊ะๆ:
{{
  "model_used": "Gemini 3.8 Flash",
  "grounded_with_search": true,
  "coach_summary": "สรุปแผนการฝึกและการกิน 2-3 ประโยคภาษาไทยที่ชัดเจน",
  "science_takeaways": [
    "โปรตีน ... g/กก. ตามงานวิจัย Morton et al. / ISSN",
    "พลังงานส่วนเกิน +... kcal/วัน เพื่อเพิ่ม ~0.3-0.5 กก./สัปดาห์ (Iraki et al.)",
    "ปริมาณเซต ... เซต/กล้ามเนื้อ/สัปดาห์ พัก ... วิ (Schoenfeld et al.)"
  ],
  "nutrition_plan": {{
    "daily_kcal": 2400,
    "protein_g": 90,
    "carbs_g": 330,
    "fat_g": 67,
    "surplus_kcal": 350,
    "meal_advice": "คำแนะนำการกิน+เกนเนอร์สั้นๆ 1-2 ประโยค"
  }},
  "settings_patch": {{
    "start_weight": {w:.1},
    "target_weight_min": 50.0,
    "target_weight_max": 55.0,
    "default_rest_seconds": 90,
    "height_cm": {h:.0},
    "age": {age},
    "sex": "{sex}",
    "activity_multiplier": 1.5,
    "bulk_surplus_kcal": 350,
    "protein_per_kg": 1.8
  }},
  "exercises": [
    {{
      "id": "pushups",
      "split_key": "upper_a",
      "sort_order": 1,
      "name_en": "Push-ups",
      "name_th": "วิดพื้น",
      "muscle_group": "อก, ไหล่, หลังแขน",
      "metric_type": "reps",
      "per_side": false,
      "target_sets": 4,
      "target_min": 8,
      "target_max": 12,
      "tiers": ["วิดพื้นวางเข่า", "วิดพื้นปกติ", "วิดพื้นสะพายเป้"],
      "current_tier_index": 1,
      "notes": "ลงช้า 3 วิ ดันขึ้นเต็มแรง"
    }}
  ]
}}"#,
        w = req.weight_kg,
        h = req.height_cm,
        age = req.age,
        sex = req.sex,
        goal = req.goal,
        loc = req.location
    )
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

    #[test]
    fn parses_recommended_plan_json() {
        let sample = r#"```json
        {
          "model_used": "Gemini 3.8 Flash",
          "grounded_with_search": true,
          "coach_summary": "แผนเพิ่มน้ำหนักและกล้ามเนื้อที่บ้าน 4 วัน",
          "science_takeaways": ["โปรตีน 1.8 g/กก. (ISSN/Morton)"],
          "nutrition_plan": {
            "daily_kcal": 2400,
            "protein_g": 81,
            "carbs_g": 340,
            "fat_g": 67,
            "surplus_kcal": 350,
            "meal_advice": "กินข้าว 3 มื้อ + เกนเนอร์หลังเล่น"
          },
          "settings_patch": {
            "start_weight": 45.0,
            "target_weight_min": 50.0,
            "target_weight_max": 55.0,
            "default_rest_seconds": 90,
            "height_cm": 170.0,
            "age": 22,
            "sex": "male",
            "activity_multiplier": 1.5,
            "bulk_surplus_kcal": 350,
            "protein_per_kg": 1.8
          },
          "exercises": [
            {
              "id": "pushups",
              "split_key": "upper_a",
              "sort_order": 1,
              "name_en": "Push-ups",
              "name_th": "วิดพื้น",
              "muscle_group": "อก",
              "metric_type": "reps",
              "per_side": false,
              "target_sets": 4,
              "target_min": 8,
              "target_max": 12,
              "tiers": ["วางเข่า", "ปกติ", "สะพายเป้"],
              "current_tier_index": 1,
              "notes": "ลงช้า 3 วิ"
            }
          ]
        }
        ```"#;

        let plan = parse_plan_json(sample).expect("parse plan json");
        assert_eq!(plan.nutrition_plan.daily_kcal, 2400);
        assert_eq!(plan.exercises.len(), 1);
    }
}
