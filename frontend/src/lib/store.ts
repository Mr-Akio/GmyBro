import { writable, get } from 'svelte/store';
import { syncWithServer } from './api';
import { buildChecklistFromAiProteinList } from './calculators';
import { formatLocalDate } from './date';
import { getSafeGameState, STREAK_FREEZE_COST_GEMS } from './gamification';
import { createDemoData, createInitialState } from './seed';
import type {
  AiMealItem,
  AppSettings,
  Exercise,
  FatigueRating,
  GmyBroState,
  NutritionChecklistItem,
  ProgramSplit,
  SetLogEntry,
  SplitKey,
  WeightLog,
  WorkoutLog
} from './types';

const STORAGE_KEY = 'gmybro_state_v1';

function loadState(): GmyBroState {
  const fallback = createInitialState();
  if (typeof localStorage === 'undefined') return fallback;
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as Partial<GmyBroState>;
    return {
      settings: { ...fallback.settings, ...parsed.settings },
      exercises:
        Array.isArray(parsed.exercises) && parsed.exercises.length > 0
          ? parsed.exercises
          : fallback.exercises,
      checklist_items:
        Array.isArray(parsed.checklist_items) && parsed.checklist_items.length > 0
          ? parsed.checklist_items
          : fallback.checklist_items,
      workout_logs: Array.isArray(parsed.workout_logs) ? parsed.workout_logs : [],
      nutrition_logs: Array.isArray(parsed.nutrition_logs) ? parsed.nutrition_logs : [],
      weight_logs: Array.isArray(parsed.weight_logs) ? parsed.weight_logs : [],
      sync: { ...fallback.sync, ...parsed.sync }
    };
  } catch {
    return fallback;
  }
}

export const appState = writable<GmyBroState>(loadState());
export const syncStatus = writable<{
  state: 'idle' | 'syncing' | 'ok' | 'error';
  message: string;
}>({ state: 'idle', message: '' });

export type AppTabKey = 'workout' | 'bulk' | 'stats' | 'routines';
export const activeTab = writable<AppTabKey>('workout');
export const soundEnabledStore = writable<boolean>(true);

export interface XpBurst {
  id: number;
  label: string;
}

export const xpBurst = writable<XpBurst | null>(null);
let xpTimer: ReturnType<typeof setTimeout> | null = null;
let xpSeq = 0;

export function triggerXpBurst(label: string): void {
  xpSeq += 1;
  const id = xpSeq;
  xpBurst.set({ id, label });
  if (xpTimer) clearTimeout(xpTimer);
  xpTimer = setTimeout(() => {
    xpBurst.update((curr) => (curr?.id === id ? null : curr));
  }, 1400);
}

export interface ToastNotice {
  id: number;
  message: string;
  tone: 'success' | 'info' | 'warning' | 'error';
}

export const toastNotice = writable<ToastNotice | null>(null);
let toastTimer: ReturnType<typeof setTimeout> | null = null;
let toastSeq = 0;

export function showToast(
  message: string,
  tone: ToastNotice['tone'] = 'success',
  durationMs: number = 2600
): void {
  toastSeq += 1;
  const id = toastSeq;
  toastNotice.set({ id, message, tone });
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toastNotice.update((curr) => (curr?.id === id ? null : curr));
  }, durationMs);
}

let syncTimer: ReturnType<typeof setTimeout> | null = null;
let mutationSeq = 0;

function persist(next: GmyBroState, scheduleRemoteSync: boolean = true): void {
  if (typeof localStorage !== 'undefined') {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      // Ignore storage quota errors
    }
  }

  if (
    scheduleRemoteSync &&
    next.sync.apiBaseUrl.trim() !== '' &&
    next.sync.token.trim() !== '' &&
    (typeof navigator === 'undefined' || navigator.onLine)
  ) {
    if (syncTimer) clearTimeout(syncTimer);
    syncTimer = setTimeout(() => {
      void runSync(true);
    }, 1500);
  }
}

function mutate(updater: (draft: GmyBroState) => GmyBroState, syncRemote: boolean = true): void {
  if (syncRemote) {
    mutationSeq += 1;
  }
  appState.update((curr) => {
    const next = updater(curr);
    if (syncRemote) {
      next.sync = { ...next.sync, pendingSync: true };
    }
    persist(next, syncRemote);
    return next;
  });
}

export async function runSync(silent: boolean = false): Promise<boolean> {
  const snapshot = get(appState);
  if (!snapshot.sync.apiBaseUrl.trim() || !snapshot.sync.token.trim()) {
    if (!silent) {
      syncStatus.set({ state: 'error', message: 'ยังไม่ได้ตั้งค่า API URL หรือ PIN' });
    }
    return false;
  }

  const seqAtStart = mutationSeq;
  syncStatus.set({
    state: 'syncing',
    message: 'กำลังซิงก์ (ถ้ารอ Render ตื่นอาจใช้เวลา 30-50 วิ)...'
  });

  try {
    const remote = await syncWithServer(snapshot);
    const syncedAt = new Date().toISOString();
    const mutatedDuringSync = mutationSeq !== seqAtStart;

    if (mutatedDuringSync) {
      // Keep newer local edits made while the sync request was in flight, then re-sync
      appState.update((curr) => {
        const next: GmyBroState = {
          ...curr,
          sync: {
            ...curr.sync,
            lastSyncedAt: syncedAt,
            pendingSync: true
          }
        };
        persist(next, true);
        return next;
      });
      syncStatus.set({ state: 'idle', message: 'กำลังอัปเดตข้อมูลล่าสุด...' });
      return true;
    }

    appState.update((curr) => {
      const next: GmyBroState = {
        settings: remote.settings,
        exercises: remote.exercises,
        checklist_items: remote.checklist_items,
        workout_logs: remote.workout_logs,
        nutrition_logs: remote.nutrition_logs,
        weight_logs: remote.weight_logs,
        sync: {
          ...curr.sync,
          lastSyncedAt: syncedAt,
          pendingSync: false
        }
      };
      persist(next, false);
      return next;
    });
    syncStatus.set({ state: 'ok', message: 'ซิงก์ข้อมูลล่าสุดแล้ว' });
    return true;
  } catch (err) {
    const msg = err instanceof Error ? err.message : 'Sync failed';
    syncStatus.set({ state: 'error', message: msg });
    return false;
  }
}

export function saveWorkoutLog(params: {
  workout_date: string;
  split_key: SplitKey;
  exercise: Exercise;
  sets_data: SetLogEntry[];
  fatigue: FatigueRating;
}): void {
  const now = new Date().toISOString();
  const id = `${params.workout_date}_${params.exercise.id}`;
  const tierName =
    params.exercise.tiers[params.exercise.current_tier_index] ?? params.exercise.name_en;

  const entry: WorkoutLog = {
    id,
    workout_date: params.workout_date,
    split_key: params.split_key,
    exercise_id: params.exercise.id,
    tier_index: params.exercise.current_tier_index,
    tier_name: tierName,
    sets_data: params.sets_data,
    fatigue: params.fatigue,
    completed_at: now,
    updated_at: now
  };

  mutate((s) => {
    const filtered = s.workout_logs.filter((l) => l.id !== id);
    return { ...s, workout_logs: [entry, ...filtered] };
  });
}

export function upgradeExerciseTier(exerciseId: string): void {
  mutate((s) => ({
    ...s,
    exercises: s.exercises.map((ex) => {
      if (ex.id !== exerciseId) return ex;
      const nextTier = Math.min(ex.current_tier_index + 1, ex.tiers.length - 1);
      return { ...ex, current_tier_index: nextTier, updated_at: new Date().toISOString() };
    })
  }));
}

export function bumpExerciseTargetMax(exerciseId: string, delta: number = 2): void {
  mutate((s) => ({
    ...s,
    exercises: s.exercises.map((ex) =>
      ex.id === exerciseId
        ? { ...ex, target_max: ex.target_max + delta, updated_at: new Date().toISOString() }
        : ex
    )
  }));
}

export function saveNutritionDay(params: {
  log_date: string;
  checked_item_ids: string[];
  gainer_scoops: number;
  protein_snacks: string;
  estimated_kcal?: number;
  estimated_protein_g?: number;
  estimated_carbs_g?: number;
  estimated_fat_g?: number;
  ai_entries?: AiMealItem[];
  ai_tip?: string;
}): void {
  const now = new Date().toISOString();
  mutate((s) => {
    const existing = s.nutrition_logs.find((n) => n.log_date === params.log_date);
    const others = s.nutrition_logs.filter((n) => n.log_date !== params.log_date);
    return {
      ...s,
      nutrition_logs: [
        {
          log_date: params.log_date,
          checked_item_ids: params.checked_item_ids,
          gainer_scoops: Math.max(0, params.gainer_scoops),
          protein_snacks: params.protein_snacks,
          estimated_kcal: params.estimated_kcal ?? existing?.estimated_kcal ?? 0,
          estimated_protein_g: params.estimated_protein_g ?? existing?.estimated_protein_g ?? 0,
          estimated_carbs_g: params.estimated_carbs_g ?? existing?.estimated_carbs_g ?? 0,
          estimated_fat_g: params.estimated_fat_g ?? existing?.estimated_fat_g ?? 0,
          ai_entries: params.ai_entries ?? existing?.ai_entries ?? [],
          ai_tip: params.ai_tip ?? existing?.ai_tip ?? '',
          updated_at: now
        },
        ...others
      ]
    };
  });
}

export function saveWeightLog(params: { log_date: string; weight_kg: number; note: string }): void {
  const now = new Date().toISOString();
  const entry: WeightLog = {
    id: `wt_${params.log_date}`,
    log_date: params.log_date,
    weight_kg: Number(params.weight_kg.toFixed(1)),
    note: params.note.trim(),
    updated_at: now
  };
  mutate((s) => {
    const others = s.weight_logs.filter((w) => w.log_date !== params.log_date);
    const combined = [...others, entry].sort((a, b) => a.log_date.localeCompare(b.log_date));
    return { ...s, weight_logs: combined };
  });
}

export function updateSettings(settings: AppSettings): void {
  mutate((s) => ({ ...s, settings }));
}

export function updateExercise(updated: Exercise): void {
  mutate((s) => {
    const exists = s.exercises.some((e) => e.id === updated.id);
    const exercises = exists
      ? s.exercises.map((e) => (e.id === updated.id ? { ...updated, updated_at: new Date().toISOString() } : e))
      : [...s.exercises, { ...updated, updated_at: new Date().toISOString() }];
    return { ...s, exercises };
  });
}

export function deleteExercise(exerciseId: string): void {
  mutate((s) => ({
    ...s,
    exercises: s.exercises.filter((e) => e.id !== exerciseId)
  }));
}

export function applyAiPlan(
  settingsPatch: AppSettings,
  splits: ProgramSplit[],
  exercises: Exercise[],
  proteinList?: string[]
): void {
  const now = new Date().toISOString();
  mutate((s) => ({
    ...s,
    settings: {
      ...s.settings,
      ...settingsPatch,
      program_splits: splits.length > 0 ? splits : s.settings.program_splits
    },
    exercises: exercises.map((ex, idx) => ({
      ...ex,
      sort_order: ex.sort_order || idx + 1,
      updated_at: now
    })),
    checklist_items:
      proteinList && proteinList.length > 0
        ? buildChecklistFromAiProteinList(proteinList)
        : s.checklist_items
  }));
}

export function applyAiProteinChecklist(proteinList: string[]): void {
  if (!proteinList || proteinList.length === 0) return;
  mutate((s) => ({
    ...s,
    checklist_items: buildChecklistFromAiProteinList(proteinList)
  }));
}

export function claimDailyQuest(claimKey: string): void {
  mutate((s) => {
    const game = getSafeGameState(s);
    if (game.claimed_quest_keys.includes(claimKey)) return s;
    return {
      ...s,
      settings: {
        ...s.settings,
        game_state: {
          ...game,
          claimed_quest_keys: [...game.claimed_quest_keys, claimKey]
        }
      }
    };
  });
}

export function buyStreakFreeze(availableGems: number): boolean {
  if (availableGems < STREAK_FREEZE_COST_GEMS) return false;
  mutate((s) => {
    const game = getSafeGameState(s);
    return {
      ...s,
      settings: {
        ...s.settings,
        game_state: {
          ...game,
          streak_freezes: game.streak_freezes + 1,
          gems_spent: game.gems_spent + STREAK_FREEZE_COST_GEMS
        }
      }
    };
  });
  return true;
}

export function useStreakFreezeOnDate(dateStr: string): void {
  mutate((s) => {
    const game = getSafeGameState(s);
    if (game.streak_freezes <= 0 || game.frozen_dates.includes(dateStr)) return s;
    return {
      ...s,
      settings: {
        ...s.settings,
        game_state: {
          ...game,
          streak_freezes: game.streak_freezes - 1,
          frozen_dates: [...game.frozen_dates, dateStr]
        }
      }
    };
  });
}

export function markDayCelebrated(dateStr: string = formatLocalDate()): void {
  mutate((s) => {
    const game = getSafeGameState(s);
    if (game.celebrated_dates.includes(dateStr)) return s;
    return {
      ...s,
      settings: {
        ...s.settings,
        game_state: {
          ...game,
          celebrated_dates: [...game.celebrated_dates, dateStr]
        }
      }
    };
  });
}

export function quickDrinkGainerToday(): void {
  const today = formatLocalDate();
  const now = new Date().toISOString();
  mutate((s) => {
    const existing = s.nutrition_logs.find((n) => n.log_date === today);
    const others = s.nutrition_logs.filter((n) => n.log_date !== today);
    const checked = new Set(existing?.checked_item_ids ?? []);
    checked.add('gainer');
    const nextScoops = Math.max(2, existing?.gainer_scoops ?? 0);
    return {
      ...s,
      nutrition_logs: [
        {
          log_date: today,
          checked_item_ids: Array.from(checked),
          gainer_scoops: nextScoops,
          protein_snacks: existing?.protein_snacks ?? '',
          estimated_kcal: existing?.estimated_kcal ?? 0,
          estimated_protein_g: existing?.estimated_protein_g ?? 0,
          estimated_carbs_g: existing?.estimated_carbs_g ?? 0,
          estimated_fat_g: existing?.estimated_fat_g ?? 0,
          ai_entries: existing?.ai_entries ?? [],
          ai_tip: existing?.ai_tip ?? '',
          updated_at: now
        },
        ...others
      ]
    };
  });
}

export function updateChecklistItems(items: NutritionChecklistItem[]): void {
  mutate((s) => ({ ...s, checklist_items: items }));
}

export function updateSyncConfig(apiBaseUrl: string, token: string, localGeminiKey?: string): void {
  appState.update((curr) => {
    const next: GmyBroState = {
      ...curr,
      sync: {
        ...curr.sync,
        apiBaseUrl: apiBaseUrl.trim(),
        token: token.trim(),
        localGeminiKey:
          localGeminiKey !== undefined ? localGeminiKey.trim() : curr.sync.localGeminiKey
      }
    };
    persist(next, false);
    return next;
  });
}

export function loadDemoShowcaseData(): void {
  appState.update((curr) => {
    const demo = createDemoData({ ...createInitialState(), sync: curr.sync });
    persist(demo, false);
    return demo;
  });
}

export function resetAllLocalData(): void {
  appState.update((curr) => {
    const clean = { ...createInitialState(), sync: curr.sync };
    persist(clean, false);
    return clean;
  });
}

export function importStateJson(raw: string): void {
  const parsed = JSON.parse(raw) as GmyBroState;
  if (!parsed || !Array.isArray(parsed.exercises)) {
    throw new Error('ไฟล์ Backup ไม่ถูกต้อง');
  }
  appState.update((curr) => {
    const next: GmyBroState = {
      ...createInitialState(),
      ...parsed,
      sync: curr.sync
    };
    persist(next, true);
    return next;
  });
}
