import { DEFAULT_SPLITS } from './seed';
import type { HeatmapDay, NutritionLog, ProgramSplit, SplitKey, WorkoutLog } from './types';

export function formatLocalDate(date: Date = new Date()): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, '0');
  const d = String(date.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function addDays(dateStr: string, days: number): string {
  const [y, m, d] = dateStr.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  dt.setDate(dt.getDate() + days);
  return formatLocalDate(dt);
}

export function getActiveSplits(splits?: ProgramSplit[]): ProgramSplit[] {
  return splits && splits.length > 0 ? splits : DEFAULT_SPLITS;
}

export function splitForDate(dateStr: string, splits?: ProgramSplit[]): SplitKey {
  const [y, m, d] = dateStr.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  const weekday = dt.getDay();
  const list = getActiveSplits(splits);
  const found = list.find((s) => Array.isArray(s.weekdays) && s.weekdays.includes(weekday));
  return found ? found.key : 'rest';
}

export function getSplitMeta(
  key: string,
  splits?: ProgramSplit[]
): { title: string; subtitle: string; badge: string; duration: string } {
  if (key === 'rest') {
    return SPLIT_META.rest;
  }
  const found = getActiveSplits(splits).find((s) => s.key === key);
  if (found) {
    return {
      title: found.title,
      subtitle: found.subtitle,
      badge: found.badge,
      duration: found.duration
    };
  }
  return (
    SPLIT_META[key] ?? {
      title: key,
      subtitle: 'โปรแกรมฝึกของคุณ',
      badge: 'ฝึก',
      duration: '~30 นาที'
    }
  );
}

export const SPLIT_META: Record<
  string,
  { title: string; subtitle: string; badge: string; duration: string }
> = {
  upper_a: {
    title: 'Upper A',
    subtitle: 'อก, ไหล่, หลังแขน',
    badge: 'จันทร์',
    duration: '~25 นาที'
  },
  lower_a: {
    title: 'Lower A',
    subtitle: 'ต้นขา, ก้น, น่อง',
    badge: 'อังคาร',
    duration: '~25 นาที'
  },
  upper_b: {
    title: 'Upper B',
    subtitle: 'หลัง, หน้าแขน, อก',
    badge: 'พฤหัส',
    duration: '~25 นาที'
  },
  lower_b: {
    title: 'Lower B',
    subtitle: 'ขา, แกนกลางลำตัว',
    badge: 'ศุกร์',
    duration: '~25 นาที'
  },
  rest: {
    title: 'Rest Day',
    subtitle: 'วันพักฟื้นกล้ามเนื้อ & กินให้ถึง',
    badge: 'พักผ่อน',
    duration: 'ฟื้นตัว'
  }
};

export function thaiWeekday(dateStr: string): string {
  const [y, m, d] = dateStr.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  const names = ['อาทิตย์', 'จันทร์', 'อังคาร', 'พุธ', 'พฤหัสบดี', 'ศุกร์', 'เสาร์'];
  return names[dt.getDay()] ?? '';
}

export function computeDayLevel(
  dateStr: string,
  workoutCount: number,
  nutritionChecked: number,
  nutritionTotal: number,
  gainerScoops: number
): 0 | 1 | 2 | 3 | 4 {
  const hasWorkout = workoutCount > 0;
  const nutritionDone = nutritionTotal > 0 && nutritionChecked >= nutritionTotal;
  const hasAnyNutrition = nutritionChecked > 0 || gainerScoops > 0;
  const isRest = splitForDate(dateStr) === 'rest';

  if (hasWorkout && nutritionDone) return 4;
  if (hasWorkout && hasAnyNutrition) return 3;
  if (hasWorkout) return 2;
  if (isRest && nutritionDone && gainerScoops > 0) return 4;
  if (nutritionDone) return 2;
  if (hasAnyNutrition) return 1;
  return 0;
}

export function buildHeatmap(
  workoutLogs: WorkoutLog[],
  nutritionLogs: NutritionLog[],
  nutritionTotal: number,
  spanDays: number = 112,
  endDate: string = formatLocalDate()
): { days: HeatmapDay[]; streak: number; totalWorkouts: number } {
  const workoutCounts = new Map<string, number>();
  const uniqueSessions = new Set<string>();

  for (const log of workoutLogs) {
    workoutCounts.set(log.workout_date, (workoutCounts.get(log.workout_date) ?? 0) + 1);
    uniqueSessions.add(`${log.workout_date}_${log.split_key}`);
  }

  const nutritionMap = new Map<string, { checked: number; scoops: number }>();
  for (const nl of nutritionLogs) {
    nutritionMap.set(nl.log_date, {
      checked: nl.checked_item_ids.length,
      scoops: nl.gainer_scoops
    });
  }

  const days: HeatmapDay[] = [];
  for (let i = spanDays - 1; i >= 0; i--) {
    const date = addDays(endDate, -i);
    const wCount = workoutCounts.get(date) ?? 0;
    const nut = nutritionMap.get(date) ?? { checked: 0, scoops: 0 };
    const level = computeDayLevel(date, wCount, nut.checked, nutritionTotal, nut.scoops);
    days.push({
      date,
      level,
      workout_count: wCount,
      nutrition_checked: nut.checked,
      nutrition_total: nutritionTotal,
      gainer_scoops: nut.scoops
    });
  }

  let streak = 0;
  for (let i = days.length - 1; i >= 0; i--) {
    const day = days[i];
    if (day.level > 0) {
      streak++;
    } else if (day.date < endDate) {
      break;
    }
  }

  return {
    days,
    streak,
    totalWorkouts: uniqueSessions.size
  };
}
