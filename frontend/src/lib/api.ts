import type {
  AiMealItem,
  AppSettings,
  Exercise,
  GmyBroState,
  NutritionChecklistItem,
  NutritionLog,
  ProgramSplit,
  WeightLog,
  WorkoutLog
} from './types';

export interface AnalyzeMealResult {
  items: AiMealItem[];
  total_kcal: number;
  total_protein_g: number;
  total_carbs_g: number;
  total_fat_g: number;
  matched_checklist_ids: string[];
  gainer_scoops_delta: number;
  bulk_tip: string;
}

interface UnlockResponse {
  token: string;
  token_type: string;
}

interface SyncResponse {
  settings: AppSettings;
  exercises: Exercise[];
  checklist_items: NutritionChecklistItem[];
  workout_logs: WorkoutLog[];
  nutrition_logs: NutritionLog[];
  weight_logs: WeightLog[];
}

function normalizeUrl(baseUrl: string): string {
  const trimmed = baseUrl.trim().replace(/\/+$/, '');
  if (!trimmed) return '';
  if (/^https?:\/\//i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
}

export async function pingHealth(apiBaseUrl: string): Promise<boolean> {
  const base = normalizeUrl(apiBaseUrl);
  if (!base) return false;
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 55000); // Render cold-start safe
  try {
    const res = await fetch(`${base}/api/health`, { signal: controller.signal });
    return res.ok;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}

export async function unlockWithPin(apiBaseUrl: string, pin: string): Promise<string> {
  const base = normalizeUrl(apiBaseUrl);
  if (!base) throw new Error('กรุณาระบุ API URL ก่อนเชื่อมต่อ');

  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 60000);

  try {
    const res = await fetch(`${base}/api/auth/unlock`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ pin }),
      signal: controller.signal
    });

    if (!res.ok) {
      const err = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(err.error ?? `Unlock failed (${res.status})`);
    }

    const data = (await res.json()) as UnlockResponse;
    return data.token;
  } finally {
    clearTimeout(timer);
  }
}

export async function syncWithServer(state: GmyBroState): Promise<SyncResponse> {
  const base = normalizeUrl(state.sync.apiBaseUrl);
  if (!base || !state.sync.token) {
    throw new Error('ยังไม่ได้เชื่อมต่อ Rust API หรือยังไม่ได้ใส่ PIN');
  }

  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 65000);

  try {
    const res = await fetch(`${base}/api/sync`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Authorization: `Bearer ${state.sync.token}`
      },
      body: JSON.stringify({
        settings: state.settings,
        exercises: state.exercises,
        checklist_items: state.checklist_items,
        workout_logs: state.workout_logs,
        nutrition_logs: state.nutrition_logs,
        weight_logs: state.weight_logs
      }),
      signal: controller.signal
    });

    if (res.status === 401) {
      throw new Error('Token หมดอายุ กรุณาใส่ PIN ใหม่');
    }
    if (!res.ok) {
      const err = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(err.error ?? `Sync failed (${res.status})`);
    }

    return (await res.json()) as SyncResponse;
  } finally {
    clearTimeout(timer);
  }
}

export async function analyzeMealWithAi(params: {
  state: GmyBroState;
  text: string;
  imageBase64?: string;
  imageMimeType?: string;
  currentWeightKg: number;
  targetKcal: number;
  targetProteinG: number;
}): Promise<AnalyzeMealResult> {
  const { state, text, imageBase64, imageMimeType, currentWeightKg, targetKcal, targetProteinG } =
    params;
  const base = normalizeUrl(state.sync.apiBaseUrl);

  // Preferred secure path: via Rust backend behind PIN JWT
  if (base && state.sync.token) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 60000);
    try {
      const res = await fetch(`${base}/api/ai/analyze-meal`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Authorization: `Bearer ${state.sync.token}`
        },
        body: JSON.stringify({
          text,
          image_base64: imageBase64 ?? null,
          image_mime_type: imageMimeType ?? null,
          current_weight_kg: currentWeightKg,
          target_kcal: targetKcal,
          target_protein_g: targetProteinG
        }),
        signal: controller.signal
      });
      if (res.ok) {
        return (await res.json()) as AnalyzeMealResult;
      }
      const err = (await res.json().catch(() => ({}))) as { error?: string };
      // If backend doesn't have GEMINI_API_KEY, fall back to browser-local key if provided
      if (!state.sync.localGeminiKey.trim()) {
        throw new Error(err.error ?? `AI analysis failed (${res.status})`);
      }
    } finally {
      clearTimeout(timer);
    }
  }

  // Fallback path: user's own local-only Gemini API key in browser localStorage
  const localKey = state.sync.localGeminiKey.trim();
  if (!localKey) {
    throw new Error('กรุณาเชื่อมต่อ Rust API หรือใส่ Gemini API Key ในปุ่ม Cloud มุมขวาบนก่อนครับ');
  }

  const hasImage = Boolean(imageBase64);
  const sourceDesc =
    hasImage && !text.trim()
      ? 'วิเคราะห์อาหารและปริมาณจากรูปภาพที่แนบมา'
      : hasImage
        ? `วิเคราะห์อาหารจากรูปภาพที่แนบมา พร้อมข้อมูลเพิ่มเติมจากผู้ใช้: "${text}"`
        : `รายการที่ผู้ใช้พิมพ์: "${text}"`;

  const prompt = `คุณคือโภชนากรสายเพิ่มกล้ามเนื้อและเพิ่มน้ำหนัก (Clean Bulk) สำหรับคนไทย
จงวิเคราะห์รายการอาหารและกะปริมาณเป็นส่วนย่อยๆ แล้วตอบเป็น JSON เท่านั้น
ข้อมูลผู้ใช้: น้ำหนัก ${currentWeightKg.toFixed(1)} กก., เป้าหมายวันละ ~${targetKcal} kcal, โปรตีน ~${targetProteinG}g
${sourceDesc}

หมายเหตุ:
- ถ้ามีรูปภาพ ให้แยกแต่ละอย่างที่เห็นในจาน/แก้วพร้อมปริมาณคร่าวๆ ในชื่อ (เช่น "ข้าวสวย ~1.5 ทัพพี", "ไก่ย่าง ~120g")
- ถ้ามีการพูดถึงหรือเห็นเกนเนอร์ / BAAM MASS SOY XXXXL / mass gainer ให้ประมาณ ~550 kcal, โปรตีน 23g, คาร์บ 105g, ไขมัน 3g ต่อ 1 สกู๊ป (ถ้าเขียน 1 แก้ว/เซิร์ฟ ให้ถือว่า 2 สกู๊ป)
- matched_checklist_ids เลือกได้จาก: "meal_breakfast", "meal_lunch", "meal_dinner", "gainer"
- bulk_tip ให้คำแนะนำสั้นๆ 1 ประโยคภาษาไทย

ตอบเป็น JSON รูปแบบนี้เป๊ะๆ:
{"items":[{"name":"ชื่ออาหาร","kcal":500,"protein_g":20,"carbs_g":65,"fat_g":15}],"total_kcal":500,"total_protein_g":20,"total_carbs_g":65,"total_fat_g":15,"matched_checklist_ids":["meal_lunch"],"gainer_scoops_delta":0,"bulk_tip":"คำแนะนำสั้นๆ"}`;

  const parts: Array<Record<string, unknown>> = [{ text: prompt }];
  if (imageBase64) {
    parts.push({
      inline_data: {
        mime_type: imageMimeType ?? 'image/jpeg',
        data: imageBase64
      }
    });
  }

  const localCandidates = [
    'gemini-3.5-flash-lite',
    'gemini-3.1-flash-lite',
    'gemini-flash-lite-latest',
    'gemini-flash-latest'
  ];

  let res: Response | null = null;
  for (const model of localCandidates) {
    res = await fetch(
      `https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent`,
      {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-goog-api-key': localKey
        },
        body: JSON.stringify({
          contents: [{ parts }],
          generationConfig: {
            temperature: 0.2,
            responseMimeType: 'application/json'
          }
        })
      }
    );
    if (res.status !== 404 && res.status !== 503 && res.status !== 429) {
      break;
    }
  }

  if (!res) {
    throw new Error('ไม่สามารถเชื่อมต่อ Gemini API ได้');
  }

  if (!res.ok) {
    throw new Error(`Gemini API ตอบกลับผิดพลาด (${res.status}) — ตรวจสอบ API Key อีกครั้ง`);
  }

  const payload = (await res.json()) as {
    candidates?: Array<{ content?: { parts?: Array<{ text?: string }> } }>;
  };
  const raw = payload.candidates?.[0]?.content?.parts?.[0]?.text;
  if (!raw) throw new Error('Gemini ไม่ได้ส่งข้อความตอบกลับมา');

  const cleaned = raw
    .trim()
    .replace(/^```json\s*/i, '')
    .replace(/^```\s*/i, '')
    .replace(/```$/i, '')
    .trim();

  return JSON.parse(cleaned) as AnalyzeMealResult;
}

export interface RecommendPlanRequest {
  weight_kg: number;
  height_cm: number;
  age: number;
  sex: 'male' | 'female';
  goal: 'bulk_muscle' | 'weight_gain' | 'recomp';
  location: 'home_bodyweight' | 'home_dumbbells' | 'gym';
  days_per_week: number;
  minutes_per_session: number;
  focus_area: string;
  protein_sources: string[];
  extra_note: string;
}

export interface ResearchReference {
  citation: string;
  finding: string;
  url?: string | null;
}

export interface RecommendPlanResponse {
  model_used: string;
  grounded_with_search: boolean;
  program_name: string;
  coach_summary: string;
  science_takeaways: string[];
  references: ResearchReference[];
  nutrition_plan: {
    daily_kcal: number;
    protein_g: number;
    carbs_g: number;
    fat_g: number;
    surplus_kcal: number;
    meal_advice: string;
    protein_list?: string[];
  };
  settings_patch: AppSettings;
  splits: ProgramSplit[];
  exercises: Exercise[];
}

export async function recommendPlanWithAi(
  state: GmyBroState,
  req: RecommendPlanRequest
): Promise<RecommendPlanResponse> {
  const base = normalizeUrl(state.sync.apiBaseUrl);

  // Preferred path: Rust backend (Search Grounding via 2.5 + Synthesis via Gemini 3.8 Flash)
  if (base && state.sync.token) {
    const controller = new AbortController();
    const timer = setTimeout(
      () => controller.abort(new Error('หมดเวลารอเซิร์ฟเวอร์ (Render อาจกำลังตื่น) กรุณากดใหม่อีกครั้ง')),
      95000
    );
    try {
      const res = await fetch(`${base}/api/ai/recommend-plan`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Authorization: `Bearer ${state.sync.token}`
        },
        body: JSON.stringify(req),
        signal: controller.signal
      });
      if (res.ok) {
        return (await res.json()) as RecommendPlanResponse;
      }
      const err = (await res.json().catch(() => ({}))) as { error?: string };
      if (!state.sync.localGeminiKey.trim()) {
        throw new Error(err.error ?? `AI plan failed (${res.status})`);
      }
    } finally {
      clearTimeout(timer);
    }
  }

  // Fallback path: browser-local Gemini 3.8 Flash
  const localKey = state.sync.localGeminiKey.trim();
  if (!localKey) {
    throw new Error('กรุณาเชื่อมต่อ Rust API หรือใส่ Gemini API Key ในปุ่ม Cloud มุมขวาบนก่อนครับ');
  }

  const daysPref =
    req.days_per_week <= 0
      ? 'ให้ AI เลือกจำนวนวันและรูปแบบโปรแกรมที่เหมาะสมที่สุดตามงานวิจัยเอง'
      : `${req.days_per_week} วัน/สัปดาห์ (AI ออกแบบรูปแบบ Split ที่ดีที่สุดเอง)`;

  const proteinPref =
    req.protein_sources.length > 0 ? req.protein_sources.join(', ') : 'อาหารไทยทั่วไป';

  const prompt = `คุณคือโค้ชวิทยาศาสตร์การกีฬาและโภชนาการ (Evidence-Based Coach)
จงคิดค้นและออกแบบโปรแกรมการฝึก + แผนโภชนาการเฉพาะบุคคลเองอย่างอิสระ (ไม่ต้องฟิกรูปแบบตารางล่วงหน้า)
โดยต้องอ้างอิงเฉพาะงานวิจัยจริงที่เป็นที่ยอมรับ (ISSN Position Stand, ACSM, Morton et al. 2018, Schoenfeld et al. 2017, Iraki et al. 2019) และกรองคำตอบให้กระชับ เข้าใจง่ายสำหรับผู้ใช้
ข้อมูล: น้ำหนัก ${req.weight_kg} กก., สูง ${req.height_cm} ซม., อายุ ${req.age}, เพศ ${req.sex}, เป้าหมาย ${req.goal}, สถานที่ ${req.location}, ความถี่: ${daysPref}, ${req.minutes_per_session} นาที/ครั้ง, เน้น ${req.focus_area}, แหล่งโปรตีนที่มี: ${proteinPref}, โน้ต ${req.extra_note || '-'}
ออกแบบ splits และ exercises เองได้อย่างอิสระ (ห้ามใช้ split_key = "rest") โดยแต่ละท่ามี tiers 3 ระดับ และใส่ protein_list แนะนำปริมาณการกินต่อวันจากแหล่งโปรตีนที่เลือก
ตอบเป็น JSON รูปแบบ:
{"model_used":"Gemini 3.8 Flash","grounded_with_search":false,"program_name":"ชื่อโปรแกรม","coach_summary":"...","science_takeaways":["..."],"references":[{"citation":"Morton et al. (2018), Br J Sports Med","finding":"...","url":"https://pubmed.ncbi.nlm.nih.gov/28698222/"}],"nutrition_plan":{"daily_kcal":2400,"protein_g":90,"carbs_g":330,"fat_g":67,"surplus_kcal":350,"meal_advice":"...","protein_list":["อกไก่/หมู 150g (~35g โปรตีน)"]},"settings_patch":{"start_weight":${req.weight_kg},"target_weight_min":50,"target_weight_max":55,"default_rest_seconds":90,"height_cm":${req.height_cm},"age":${req.age},"sex":"${req.sex}","activity_multiplier":1.5,"bulk_surplus_kcal":350,"protein_per_kg":1.8},"splits":[{"key":"full_a","title":"Full Body A","subtitle":"ทั้งตัว","badge":"จันทร์","duration":"~35 นาที","weekdays":[1]}],"exercises":[{"id":"pushups","split_key":"full_a","sort_order":1,"name_en":"Push-ups","name_th":"วิดพื้น","muscle_group":"อก","metric_type":"reps","per_side":false,"target_sets":4,"target_min":8,"target_max":12,"tiers":["วางเข่า","ปกติ","สะพายเป้"],"current_tier_index":1,"notes":"ลงช้า 3 วิ"}]}`;

  const candidates = ['gemini-flash-latest', 'gemini-3.8-flash', 'gemini-3.6-flash'];
  let res: Response | null = null;
  for (const model of candidates) {
    res = await fetch(
      `https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent`,
      {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'x-goog-api-key': localKey
        },
        body: JSON.stringify({
          contents: [{ parts: [{ text: prompt }] }],
          generationConfig: { temperature: 0.2, responseMimeType: 'application/json' }
        })
      }
    );
    if (res.status !== 404 && res.status !== 503 && res.status !== 429) break;
  }

  if (!res || !res.ok) {
    throw new Error(`Gemini 3.8 API error (${res?.status ?? 'network'})`);
  }

  const payload = (await res.json()) as {
    candidates?: Array<{ content?: { parts?: Array<{ text?: string }> } }>;
  };
  const raw = payload.candidates?.[0]?.content?.parts?.[0]?.text;
  if (!raw) throw new Error('Gemini ไม่ได้ส่งข้อความตอบกลับมา');
  const cleaned = raw
    .trim()
    .replace(/^```json\s*/i, '')
    .replace(/^```\s*/i, '')
    .replace(/```$/i, '')
    .trim();
  return JSON.parse(cleaned) as RecommendPlanResponse;
}
