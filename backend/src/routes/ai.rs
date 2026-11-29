use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    auth::AuthUser,
    error::AppError,
    models::{deserialize_rounded_i32, AiMealItem, ProgramSplit},
    AppState,
};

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
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub total_kcal: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub total_protein_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub total_carbs_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub total_fat_g: i32,
    #[serde(default)]
    pub matched_checklist_ids: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub gainer_scoops_delta: i32,
    #[serde(default)]
    pub bulk_tip: String,
}

#[derive(Debug, Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GeminiCandidate {
    content: Option<GeminiContent>,
    grounding_metadata: Option<GroundingMetadata>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GroundingMetadata {
    grounding_chunks: Option<Vec<GroundingChunk>>,
}

#[derive(Debug, Deserialize)]
struct GroundingChunk {
    web: Option<GroundingWeb>,
}

#[derive(Debug, Deserialize)]
struct GroundingWeb {
    uri: Option<String>,
    title: Option<String>,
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
    let client = build_gemini_http_client();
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
    pub protein_sources: Vec<String>,
    #[serde(default)]
    pub extra_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedExercise {
    pub id: String,
    pub split_key: String,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub sort_order: i32,
    pub name_en: String,
    pub name_th: String,
    pub muscle_group: String,
    pub metric_type: String,
    pub per_side: bool,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub target_sets: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub target_min: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub target_max: i32,
    pub tiers: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub current_tier_index: i32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchReference {
    pub citation: String,
    pub finding: String,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendPlanResponse {
    pub model_used: String,
    pub grounded_with_search: bool,
    #[serde(default)]
    pub program_name: String,
    pub coach_summary: String,
    pub science_takeaways: Vec<String>,
    #[serde(default)]
    pub references: Vec<ResearchReference>,
    pub nutrition_plan: NutritionRecommendation,
    pub settings_patch: RecommendedSettingsPatch,
    #[serde(default)]
    pub splits: Vec<ProgramSplit>,
    pub exercises: Vec<RecommendedExercise>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NutritionRecommendation {
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub daily_kcal: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub protein_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub carbs_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub fat_g: i32,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub surplus_kcal: i32,
    pub meal_advice: String,
    #[serde(default)]
    pub protein_list: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedSettingsPatch {
    pub start_weight: f64,
    pub target_weight_min: f64,
    pub target_weight_max: f64,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub default_rest_seconds: i32,
    pub height_cm: f64,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub age: i32,
    pub sex: String,
    pub activity_multiplier: f64,
    #[serde(default, deserialize_with = "deserialize_rounded_i32")]
    pub bulk_surplus_kcal: i32,
    pub protein_per_kg: f64,
}

pub fn build_gemini_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(8))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

pub async fn recommend_plan(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<RecommendPlanRequest>,
) -> Result<Json<RecommendPlanResponse>, AppError> {
    let api_key = state.config.gemini_api_key.as_deref().ok_or_else(|| {
        AppError::BadRequest("ยังไม่ได้ตั้งค่า GEMINI_API_KEY บนเซิร์ฟเวอร์".to_string())
    })?;

    let client = build_gemini_http_client();

    // Step 1: Ground in real sports-science / nutrition studies via Google Search tool (Gemini 2.5)
    let (research_notes, grounded_sources, used_search) =
        fetch_research_grounding(&client, api_key, &payload).await;

    // Step 2: Synthesize & filter clean Thai plan using Gemini 3.8 Flash (20 RPD smart tier)
    let prompt = build_plan_prompt(&payload, &research_notes, &grounded_sources);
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

    // Sanitize exercise fields without locking into a hardcoded split structure
    for (idx, ex) in plan.exercises.iter_mut().enumerate() {
        let clean_key = ex.split_key.trim().to_lowercase().replace(' ', "_");
        ex.split_key = if clean_key.is_empty() || clean_key == "rest" {
            plan.splits
                .first()
                .map(|s| s.key.clone())
                .unwrap_or_else(|| format!("day_{}", (idx % 3) + 1))
        } else {
            clean_key
        };
        if ex.id.trim().is_empty() {
            ex.id = format!("ex_{}_{}", ex.split_key, idx + 1);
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

    // Ensure every split referenced by exercises exists in plan.splits
    for ex in &plan.exercises {
        if !plan.splits.iter().any(|s| s.key == ex.split_key) {
            plan.splits.push(ProgramSplit {
                key: ex.split_key.clone(),
                title: ex.split_key.replace('_', " ").to_uppercase(),
                subtitle: ex.muscle_group.clone(),
                badge: "ฝึก".to_string(),
                duration: "~30 นาที".to_string(),
                weekdays: Vec::new(),
            });
        }
    }

    // Keep real search URLs attached when Gemini returned references without URLs
    if plan.references.is_empty() && !grounded_sources.is_empty() {
        plan.references = grounded_sources
            .into_iter()
            .take(4)
            .map(|(title, uri)| ResearchReference {
                citation: title,
                finding: "แหล่งข้อมูลอ้างอิงจากการค้นคว้างานวิจัย".to_string(),
                url: Some(uri),
            })
            .collect();
    }

    Ok(Json(plan))
}

async fn fetch_research_grounding(
    client: &reqwest::Client,
    api_key: &str,
    req: &RecommendPlanRequest,
) -> (String, Vec<(String, String)>, bool) {
    let days_label = if req.days_per_week <= 0 {
        "optimal frequency decided by evidence".to_string()
    } else {
        format!("{} days/week", req.days_per_week)
    };
    let query = format!(
        "Search peer-reviewed sports science & nutrition studies (PubMed, ISSN Position Stand, ACSM, Schoenfeld, Morton, Iraki, Helms) for: goal={}, training_location={}, sex={}, weight={}kg, height={}cm, schedule={}. Return exact findings with real study authors/years on: optimal split/frequency, weekly hypertrophy sets per muscle group, rep ranges, rest intervals, caloric surplus, and protein g/kg.",
        req.goal, req.location, req.sex, req.weight_kg, req.height_cm, days_label
    );

    let url = "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent";
    let body = json!({
        "contents": [{ "parts": [{ "text": query }] }],
        "tools": [{ "google_search": {} }],
        "generationConfig": { "temperature": 0.1 }
    });

    if let Ok(res) = client
        .post(url)
        .header("x-goog-api-key", api_key)
        .timeout(std::time::Duration::from_secs(8))
        .json(&body)
        .send()
        .await
    {
        if res.status().is_success() {
            if let Ok(parsed) = res.json::<GeminiResponse>().await {
                if let Some(cand) = parsed.candidates.and_then(|c| c.into_iter().next()) {
                    let sources: Vec<(String, String)> = cand
                        .grounding_metadata
                        .and_then(|m| m.grounding_chunks)
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|chunk| chunk.web)
                        .filter_map(|w| match (w.title, w.uri) {
                            (Some(t), Some(u)) if !t.trim().is_empty() && !u.trim().is_empty() => {
                                Some((t, u))
                            }
                            _ => None,
                        })
                        .collect();

                    let txt = cand
                        .content
                        .and_then(|c| c.parts)
                        .and_then(|p| p.into_iter().next())
                        .and_then(|p| p.text)
                        .unwrap_or_default();

                    if !txt.trim().is_empty() {
                        return (txt, sources, true);
                    }
                }
            }
        }
    }

    // Verified peer-reviewed fallback consensus if search quota/network is busy
    (
        "Verified Peer-Reviewed Sports Science Studies: \
        1) Protein: Morton et al. (2018, Br J Sports Med, DOI:10.1136/bjsports-2017-097608) & ISSN Position Stand (Jäger et al., 2017, JISSN) show 1.6-2.2 g/kg/day maximizes resistance-training muscle protein accretion. \
        2) Caloric Surplus: Iraki et al. (2019, Sports) & Slater et al. (2019, Front Nutr) support +300 to +500 kcal/day for lean hypertrophy (~0.25-0.5 kg/week) while limiting fat gain. \
        3) Training Split & Frequency: Schoenfeld et al. (2016/2019, Sports Med) show training each muscle 2x/week (e.g. Full Body, Upper/Lower, or PPL) outperforms 1x/week when volume is equated; 10-20 sets/muscle/week (Schoenfeld et al., 2017, J Sports Sci) across 6-20+ reps near failure (1-3 RIR). \
        4) Rest Intervals: Schoenfeld et al. (2016, J Strength Cond Res) show 90-180s rest produces greater hypertrophy/strength than <=60s."
            .to_string(),
        vec![
            (
                "Morton et al. (2018) - Dietary protein supplementation and resistance training (Br J Sports Med)".to_string(),
                "https://pubmed.ncbi.nlm.nih.gov/28698222/".to_string(),
            ),
            (
                "Jäger et al. (2017) - International Society of Sports Nutrition Position Stand: protein and exercise (JISSN)".to_string(),
                "https://pubmed.ncbi.nlm.nih.gov/28642676/".to_string(),
            ),
            (
                "Schoenfeld et al. (2017) - Dose-response relationship between weekly resistance training volume and muscle mass (J Sports Sci)".to_string(),
                "https://pubmed.ncbi.nlm.nih.gov/27433992/".to_string(),
            ),
            (
                "Iraki et al. (2019) - Nutrition Recommendations for Bodybuilders in the Off-Season (Sports)".to_string(),
                "https://pubmed.ncbi.nlm.nih.gov/31247944/".to_string(),
            ),
        ],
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
            "gemini-flash-latest".to_string(),
            "gemini-3.8-flash".to_string(),
            "gemini-3.6-flash".to_string(),
            "gemini-3-flash".to_string(),
        ]
    };

    for model in &candidates {
        match try_generate_with_retry(client, api_key, model, &body).await {
            Ok(text) => return Ok(text),
            Err(TryError::NotFound) | Err(TryError::Overloaded) | Err(TryError::TimedOut) => continue,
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
            Err(TryError::NotFound) | Err(TryError::Overloaded) | Err(TryError::TimedOut) => continue,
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
    TimedOut,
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
            tokio::time::sleep(std::time::Duration::from_millis(350)).await;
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
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        clean_model
    );

    let res = match client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .json(body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let safe_err = e.without_url();
            tracing::error!("Gemini request error on '{}': {:?}", clean_model, safe_err);
            if safe_err.is_timeout() || safe_err.is_connect() || safe_err.is_request() {
                return Err(TryError::TimedOut);
            }
            return Err(TryError::Other(AppError::Internal(format!(
                "เชื่อมต่อ Gemini ไม่สำเร็จ: {safe_err}"
            ))));
        }
    };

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
    let url = "https://generativelanguage.googleapis.com/v1beta/models";
    let res = client
        .get(url)
        .header("x-goog-api-key", api_key)
        .send()
        .await
        .map_err(|e| {
            let safe_err = e.without_url();
            AppError::Internal(format!("Failed to list Gemini models: {safe_err}"))
        })?;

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

pub fn build_plan_prompt(
    req: &RecommendPlanRequest,
    research_notes: &str,
    grounded_sources: &[(String, String)],
) -> String {
    let days_pref = if req.days_per_week <= 0 {
        "ให้ AI เลือกจำนวนวันและโครงสร้างโปรแกรมที่เหมาะสมที่สุดตามงานวิจัยเองได้เลย".to_string()
    } else {
        format!("{} วัน/สัปดาห์ (AI ออกแบบรูปแบบ Split ที่ดีที่สุดเองได้เลย)", req.days_per_week)
    };
    let mins = if req.minutes_per_session <= 0 {
        "AI เลือกเวลาที่เหมาะสมเอง (เช่น 25-50 นาที)".to_string()
    } else {
        format!("~{} นาทีต่อครั้ง", req.minutes_per_session)
    };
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
    let proteins = if req.protein_sources.is_empty() {
        "ไม่ได้ระบุ (แนะนำอาหารไทยที่หาง่ายทั่วไป)".to_string()
    } else {
        req.protein_sources.join(", ")
    };
    let sources_text = if grounded_sources.is_empty() {
        "-".to_string()
    } else {
        grounded_sources
            .iter()
            .take(6)
            .map(|(t, u)| format!("- {t} ({u})"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        r#"คุณคือโค้ชวิทยาศาสตร์การกีฬาและโภชนาการ (Evidence-Based Coach)
จงคิดค้นและออกแบบ **โปรแกรมการฝึก + แผนโภชนาการ** ให้ผู้ใช้เองอย่างอิสระ (ไม่ต้องฟิกรูปแบบตารางล่วงหน้า — จะเป็น Full Body, Push/Pull/Legs, Upper/Lower, 3 วัน, 4 วัน หรือ 5 วันก็ได้ตามที่งานวิจัยชี้ว่าเหมาะกับคนนี้ที่สุด!)
โดยต้อง **อ้างอิงจากงานวิจัยจริงด้านล่างนี้เท่านั้น** (ห้ามแต่งชื่องานวิจัยปลอม) และ **กรองคำตอบให้กระชับ อ่านง่าย ใช้งานได้จริง**

ข้อมูลผู้ใช้:
- น้ำหนัก: {w:.1} กก. | ส่วนสูง: {h:.0} ซม. | อายุ: {age} ปี | เพศ: {sex}
- เป้าหมาย: {goal} (bulk_muscle = เพิ่มน้ำหนัก+สร้างกล้าม, weight_gain = เน้นเพิ่มน้ำหนัก, recomp = ฟิตกระชับ+สร้างกล้าม)
- สถานที่ & อุปกรณ์: {loc} (home_bodyweight = ที่บ้านตัวเปล่า/เป้/เตียง/ขอบประตู, home_dumbbells = ที่บ้านมีดัมเบล/บาร์โหน, gym = ยิมอุปกรณ์ครบ)
- ความถี่: {days_pref} | เวลา: {mins} | จุดที่อยากเน้น: {focus}
- แหล่งโปรตีนที่ผู้ใช้กิน/มีอยู่: {proteins}
- โน้ตเพิ่มเติม: {extra}

หลักฐานงานวิจัยที่ค้นคว้ามา:
{research_notes}

แหล่งอ้างอิงจริงที่พบ:
{sources_text}

ข้อกำหนด Output JSON:
- `program_name`: ชื่อโปรแกรมที่คิดให้ เช่น "Full Body Hypertrophy 3 วัน" หรือ "Push / Pull / Legs 5 วัน"
- `splits`: รายชื่อวันฝึกที่ AI ออกแบบเอง (`key` เป็น slug ตัวเล็กไม่ซ้ำและห้ามเป็น "rest", `title` เช่น "Day 1: Full Body" หรือ "Push", `subtitle` กลุ่มกล้าม, `badge` เช่น "จันทร์", `duration` เช่น "~35 นาที", `weekdays` เป็นเลขวันในสัปดาห์ 0=อาทิตย์, 1=จันทร์ ... 6=เสาร์)
- `exercises`: ท่าฝึกที่ตรงกับอุปกรณ์จริงของ `loc` โดย `split_key` ต้องตรงกับ `key` ใน `splits` และแต่ละท่ามี `tiers` 3 ระดับจากง่ายไปยาก (`metric_type` เป็น "reps" หรือ "hold_seconds")
- `references`: รายการงานวิจัยจริงที่นำมาอ้างอิง (`citation` ชื่อผู้วิจัย/ปี/วารสาร หรือชื่อบทความจริง, `finding` สรุปสั้นๆ 1 ประโยคว่านำมาใช้กับแผนนี้อย่างไร, `url` ลิงก์จริงถ้ามีจากแหล่งอ้างอิงด้านบน หรือ null ถ้าไม่มี)

ตอบเป็น JSON รูปแบบนี้เป๊ะๆ:
{{
  "model_used": "Gemini 3.8 Flash",
  "grounded_with_search": true,
  "program_name": "ชื่อโปรแกรมที่ออกแบบให้",
  "coach_summary": "สรุปแผนการฝึกและการกิน 2-3 ประโยคภาษาไทยที่กรองมาแล้ว",
  "science_takeaways": [
    "โปรตีน ... g/กก. เพราะ ...",
    "ตารางแบบ ... เพื่อให้กระตุ้นกล้ามเนื้อ ... ครั้ง/สัปดาห์"
  ],
  "references": [
    {{
      "citation": "Morton et al. (2018), Br J Sports Med",
      "finding": "โปรตีน ~1.6-2.2 g/กก./วัน ช่วยสร้างกล้ามเนื้อได้เต็มประสิทธิภาพร่วมกับเวทเทรนนิ่ง",
      "url": "https://pubmed.ncbi.nlm.nih.gov/28698222/"
    }}
  ],
  "nutrition_plan": {{
    "daily_kcal": 2400,
    "protein_g": 90,
    "carbs_g": 330,
    "fat_g": 67,
    "surplus_kcal": 350,
    "meal_advice": "คำแนะนำการกิน+เกนเนอร์สั้นๆ 1-2 ประโยค",
    "protein_list": [
      "ตัวอย่างสัดส่วนจากแหล่งโปรตีนที่เลือก เช่น อกไก่ 150g (~35g โปรตีน)",
      "ไข่ต้ม 2 ฟอง (~12g โปรตีน)"
    ]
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
  "splits": [
    {{
      "key": "full_a",
      "title": "Full Body A",
      "subtitle": "อก, หลัง, ขา",
      "badge": "จันทร์",
      "duration": "~35 นาที",
      "weekdays": [1]
    }}
  ],
  "exercises": [
    {{
      "id": "pushups",
      "split_key": "full_a",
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
          "program_name": "Full Body 3 วัน",
          "coach_summary": "แผนเพิ่มน้ำหนักและกล้ามเนื้อที่บ้าน 3 วัน",
          "science_takeaways": ["โปรตีน 1.8 g/กก. (ISSN/Morton)"],
          "references": [
            {
              "citation": "Morton et al. (2018), Br J Sports Med",
              "finding": "โปรตีน 1.6-2.2 g/กก./วัน ช่วยเพิ่มมวลกล้ามเนื้อ",
              "url": "https://pubmed.ncbi.nlm.nih.gov/28698222/"
            }
          ],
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
          "splits": [
            {
              "key": "full_a",
              "title": "Full Body A",
              "subtitle": "ทั้งตัว",
              "badge": "จันทร์",
              "duration": "~35 นาที",
              "weekdays": [1]
            }
          ],
          "exercises": [
            {
              "id": "pushups",
              "split_key": "full_a",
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
        assert_eq!(plan.splits.len(), 1);
        assert_eq!(plan.references.len(), 1);
        assert_eq!(plan.exercises.len(), 1);
    }

    #[test]
    fn parses_meal_json_with_floating_point_macros() {
        let sample = r#"```json
        {
          "items": [
            {
              "name": "ข้าวสวย + ผัดผัก",
              "kcal": 540.2,
              "protein_g": 18.6,
              "carbs_g": 82.4,
              "fat_g": 0.5
            }
          ],
          "total_kcal": 540.2,
          "total_protein_g": 18.6,
          "total_carbs_g": 82.4,
          "total_fat_g": 0.5,
          "matched_checklist_ids": ["lunch"],
          "gainer_scoops_delta": 0.5,
          "bulk_tip": "เพิ่มไขมันดีหรือโปรตีนอีกนิด"
        }
        ```"#;

        let meal = parse_meal_json(sample).expect("parse meal json with floats");
        assert_eq!(meal.items.len(), 1);
        assert_eq!(meal.items[0].kcal, 540);
        assert_eq!(meal.items[0].protein_g, 19);
        assert_eq!(meal.items[0].carbs_g, 82);
        assert_eq!(meal.items[0].fat_g, 1);
        assert_eq!(meal.total_fat_g, 1);
        assert_eq!(meal.gainer_scoops_delta, 1);
    }
}
