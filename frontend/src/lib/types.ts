export type SplitKey = string;
export type MetricType = 'reps' | 'hold_seconds';
export type FatigueRating = 'easy' | 'good' | 'exhausted';
export type ChecklistItemType = 'boolean' | 'scoops';

export interface ProgramSplit {
  key: string;
  title: string;
  subtitle: string;
  badge: string;
  duration: string;
  weekdays: number[]; // 0=Sun .. 6=Sat
}

export interface GameState {
  streak_freezes: number;
  frozen_dates: string[];
  gems_spent: number;
  claimed_quest_keys: string[];
  celebrated_dates: string[];
}

export interface AppSettings {
  start_weight: number;
  target_weight_min: number;
  target_weight_max: number;
  default_rest_seconds: number;
  height_cm: number;
  age: number;
  sex: 'male' | 'female';
  activity_multiplier: number;
  bulk_surplus_kcal: number;
  protein_per_kg: number;
  program_splits?: ProgramSplit[];
  game_state?: GameState;
}

export interface Exercise {
  id: string;
  split_key: string;
  sort_order: number;
  name_en: string;
  name_th: string;
  muscle_group: string;
  metric_type: MetricType;
  per_side: boolean;
  target_sets: number;
  target_min: number;
  target_max: number;
  tiers: string[];
  current_tier_index: number;
  notes: string;
  video_url?: string;
  updated_at?: string;
}

export interface SetLogEntry {
  set_number: number;
  value: number;
  completed: boolean;
}

export interface WorkoutLog {
  id: string;
  workout_date: string; // YYYY-MM-DD
  split_key: string;
  exercise_id: string;
  tier_index: number;
  tier_name: string;
  sets_data: SetLogEntry[];
  fatigue: FatigueRating;
  completed_at: string;
  updated_at: string;
}

export interface NutritionChecklistItem {
  id: string;
  label: string;
  item_type: ChecklistItemType;
  sort_order: number;
  active: boolean;
}

export interface AiMealItem {
  name: string;
  kcal: number;
  protein_g: number;
  carbs_g: number;
  fat_g: number;
}

export interface NutritionLog {
  log_date: string; // YYYY-MM-DD
  checked_item_ids: string[];
  gainer_scoops: number;
  protein_snacks: string;
  estimated_kcal: number;
  estimated_protein_g: number;
  estimated_carbs_g: number;
  estimated_fat_g: number;
  ai_entries: AiMealItem[];
  ai_tip: string;
  updated_at: string;
}

export interface WeightLog {
  id: string;
  log_date: string; // YYYY-MM-DD
  weight_kg: number;
  note: string;
  updated_at: string;
}

export interface SyncConfig {
  apiBaseUrl: string;
  token: string;
  localGeminiKey: string;
  lastSyncedAt: string | null;
  pendingSync: boolean;
}

export interface GmyBroState {
  settings: AppSettings;
  exercises: Exercise[];
  checklist_items: NutritionChecklistItem[];
  workout_logs: WorkoutLog[];
  nutrition_logs: NutritionLog[];
  weight_logs: WeightLog[];
  sync: SyncConfig;
}

export interface HeatmapDay {
  date: string;
  level: 0 | 1 | 2 | 3 | 4;
  workout_count: number;
  nutrition_checked: number;
  nutrition_total: number;
  gainer_scoops: number;
}
