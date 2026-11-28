import type { Exercise, WorkoutLog } from './types';

export interface ProgressionSuggestion {
  canUpgradeTier: boolean;
  canIncreaseReps: boolean;
  message: string;
  nextTierName: string | null;
}

/**
 * Checks the last 2 workout logs for this exercise at the current tier.
 * If both met target_max (or target_min when min==max) across all completed sets
 * AND both were rated 'easy' ("ชิล"), recommends upgrading tier or increasing reps.
 */
export function evaluateProgression(
  exercise: Exercise,
  logs: WorkoutLog[]
): ProgressionSuggestion | null {
  const exerciseLogs = logs
    .filter((l) => l.exercise_id === exercise.id && l.tier_index === exercise.current_tier_index)
    .sort((a, b) => b.workout_date.localeCompare(a.workout_date));

  if (exerciseLogs.length < 2) return null;

  const recentTwo = exerciseLogs.slice(0, 2);
  const bothEasy = recentTwo.every((l) => l.fatigue === 'easy');
  if (!bothEasy) return null;

  const bothHitTarget = recentTwo.every(
    (l) =>
      l.sets_data.length >= exercise.target_sets &&
      l.sets_data.every((s) => s.completed && s.value >= exercise.target_max)
  );
  if (!bothHitTarget) return null;

  const nextTier = exercise.tiers[exercise.current_tier_index + 1] ?? null;
  if (nextTier) {
    return {
      canUpgradeTier: true,
      canIncreaseReps: false,
      nextTierName: nextTier,
      message: `ทำครบเป้าและกด "ชิล" 2 รอบติดแล้ว! พร้อมอัปเกรดเป็น ${nextTier}`
    };
  }

  const unit = exercise.metric_type === 'hold_seconds' ? 'วิ' : 'ครั้ง';
  return {
    canUpgradeTier: false,
    canIncreaseReps: true,
    nextTierName: null,
    message: `ทำครบเป้าและกด "ชิล" 2 รอบติดใน Tier สูงสุดแล้ว! ลองเพิ่มเป้าเป็น ${exercise.target_max + 2} ${unit}`
  };
}
