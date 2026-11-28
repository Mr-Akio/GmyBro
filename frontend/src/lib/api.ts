import type {
  AppSettings,
  Exercise,
  GmyBroState,
  NutritionChecklistItem,
  NutritionLog,
  WeightLog,
  WorkoutLog
} from './types';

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
  return baseUrl.trim().replace(/\/+$/, '');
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
