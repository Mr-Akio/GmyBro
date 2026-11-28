import type {
  AiMealItem,
  AppSettings,
  Exercise,
  GmyBroState,
  NutritionChecklistItem,
  NutritionLog,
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
  currentWeightKg: number;
  targetKcal: number;
  targetProteinG: number;
}): Promise<AnalyzeMealResult> {
  const { state, text, currentWeightKg, targetKcal, targetProteinG } = params;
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

  const prompt = `คุณคือโภชนากรสายเพิ่มกล้ามเนื้อและเพิ่มน้ำหนัก (Clean Bulk) สำหรับคนไทย
จงวิเคราะห์รายการอาหารที่ผู้ใช้พิมพ์แล้วตอบเป็น JSON เท่านั้น
ข้อมูลผู้ใช้: น้ำหนัก ${currentWeightKg.toFixed(1)} กก., เป้าหมายวันละ ~${targetKcal} kcal, โปรตีน ~${targetProteinG}g
รายการที่ผู้ใช้พิมพ์: "${text}"

หมายเหตุ:
- ถ้ามีการพูดถึงเกนเนอร์ / BAAM MASS SOY XXXXL / mass gainer ให้ประมาณ ~550 kcal, โปรตีน 23g, คาร์บ 105g, ไขมัน 3g ต่อ 1 สกู๊ป (ถ้าเขียน 1 แก้ว/เซิร์ฟ ให้ถือว่า 2 สกู๊ป)
- matched_checklist_ids เลือกได้จาก: "meal_breakfast", "meal_lunch", "meal_dinner", "gainer"
- bulk_tip ให้คำแนะนำสั้นๆ 1 ประโยคภาษาไทย

ตอบเป็น JSON รูปแบบนี้เป๊ะๆ:
{"items":[{"name":"ชื่ออาหาร","kcal":500,"protein_g":20,"carbs_g":65,"fat_g":15}],"total_kcal":500,"total_protein_g":20,"total_carbs_g":65,"total_fat_g":15,"matched_checklist_ids":["meal_lunch"],"gainer_scoops_delta":0,"bulk_tip":"คำแนะนำสั้นๆ"}`;

  let res = await fetch(
    `https://generativelanguage.googleapis.com/v1beta/models/gemini-flash-latest:generateContent?key=${encodeURIComponent(localKey)}`,
    {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        contents: [{ parts: [{ text: prompt }] }],
        generationConfig: {
          temperature: 0.2,
          responseMimeType: 'application/json'
        }
      })
    }
  );

  if (res.status === 404 || res.status === 503 || res.status === 429) {
    res = await fetch(
      `https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-lite:generateContent?key=${encodeURIComponent(localKey)}`,
      {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          contents: [{ parts: [{ text: prompt }] }],
          generationConfig: {
            temperature: 0.2,
            responseMimeType: 'application/json'
          }
        })
      }
    );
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
