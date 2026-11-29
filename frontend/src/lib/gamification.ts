import { addDays, buildHeatmap, formatLocalDate, getActiveSplits, splitForDate } from './date';
import { DEFAULT_GAME_STATE } from './seed';
import type { GameState, GmyBroState } from './types';

export interface DailyQuest {
  id: string;
  claimKey: string;
  title: string;
  progress: number;
  target: number;
  completed: boolean;
  claimed: boolean;
  xpReward: number;
  gemReward: number;
}

export interface PathNode {
  id: string;
  title: string;
  subtitle: string;
  status: 'done' | 'current' | 'locked';
  icon: 'flame' | 'dumbbell' | 'utensils' | 'scale' | 'trophy';
}

export interface GameSummary {
  totalXp: number;
  level: number;
  rankTitle: string;
  xpInLevel: number;
  xpForNextLevel: number;
  levelProgressPct: number;
  gems: number;
  streak: number;
  streakFreezes: number;
  todayActive: boolean;
  yesterdayCanFreeze: boolean;
  yesterdayDate: string;
  dailyQuests: DailyQuest[];
  questsCompletedCount: number;
  todayWorkoutComplete: boolean;
  todayAlreadyCelebrated: boolean;
  mascotMood: 'idle' | 'cheering' | 'celebrating';
  mascotMessage: string;
  pathNodes: PathNode[];
}

export const STREAK_FREEZE_COST_GEMS = 50;

export function getSafeGameState(state: GmyBroState): GameState {
  const raw = state.settings.game_state;
  return {
    streak_freezes: raw?.streak_freezes ?? DEFAULT_GAME_STATE.streak_freezes,
    frozen_dates: Array.isArray(raw?.frozen_dates) ? raw.frozen_dates : [],
    gems_spent: raw?.gems_spent ?? 0,
    claimed_quest_keys: Array.isArray(raw?.claimed_quest_keys) ? raw.claimed_quest_keys : [],
    celebrated_dates: Array.isArray(raw?.celebrated_dates) ? raw.celebrated_dates : []
  };
}

function rankForLevel(level: number): string {
  if (level >= 12) return 'Bulk Titan';
  if (level >= 8) return 'Mass Knight';
  if (level >= 5) return 'Iron Bro';
  if (level >= 3) return 'Room Grinder';
  return 'Slim Rookie';
}

export function computeGameSummary(
  state: GmyBroState,
  today: string = formatLocalDate()
): GameSummary {
  const game = getSafeGameState(state);
  const activeChecklistCount = state.checklist_items.filter((i) => i.active).length || 4;
  const heatmap = buildHeatmap(
    state.workout_logs,
    state.nutrition_logs,
    activeChecklistCount,
    112,
    today
  );

  // Calculate streak accounting for frozen_dates
  const dayMap = new Map(heatmap.days.map((d) => [d.date, d]));
  const frozenSet = new Set(game.frozen_dates);
  let streak = 0;
  for (let i = heatmap.days.length - 1; i >= 0; i--) {
    const d = heatmap.days[i];
    if (d.level > 0 || frozenSet.has(d.date)) {
      streak++;
    } else if (d.date < today) {
      break;
    }
  }

  const yesterdayDate = addDays(today, -1);
  const yesterdayDay = dayMap.get(yesterdayDate);
  const todayDay = dayMap.get(today);
  const todayActive = (todayDay?.level ?? 0) > 0;
  const yesterdayCanFreeze =
    Boolean(yesterdayDay && yesterdayDay.level === 0 && !frozenSet.has(yesterdayDate)) &&
    game.streak_freezes > 0;

  // Compute XP deterministically from logs + claimed quests
  let baseXp = 0;
  for (const w of state.workout_logs) {
    const doneSets = w.sets_data.filter((s) => s.completed).length;
    baseXp += doneSets * 10 + (doneSets > 0 ? 20 : 0);
  }
  for (const n of state.nutrition_logs) {
    baseXp += n.checked_item_ids.length * 15 + Math.min(3, n.gainer_scoops) * 10;
  }
  baseXp += state.weight_logs.length * 25;

  const questBonusXp = game.claimed_quest_keys.length * 45;
  const totalXp = baseXp + questBonusXp;

  // Level progression: L1=0, L2=60, L3=240, L4=540 ...
  const level = Math.floor(Math.sqrt(totalXp / 60)) + 1;
  const currentLevelFloor = 60 * Math.pow(level - 1, 2);
  const nextLevelFloor = 60 * Math.pow(level, 2);
  const xpInLevel = Math.max(0, totalXp - currentLevelFloor);
  const xpForNextLevel = Math.max(60, nextLevelFloor - currentLevelFloor);
  const levelProgressPct = Math.min(100, Math.round((xpInLevel / xpForNextLevel) * 100));

  // Compute Gems: 30 starter + 10 per active workout/nutrition day + 15 per claimed quest - spent
  const activeDaysCount = heatmap.days.filter((d) => d.level > 0).length;
  const earnedGems = 30 + activeDaysCount * 10 + game.claimed_quest_keys.length * 15;
  const gems = Math.max(0, earnedGems - game.gems_spent);

  // Build Daily Quests (3 per day)
  const splits = getActiveSplits(state.settings.program_splits);
  const todayScheduledSplit = splitForDate(today, splits);
  const todayWorkouts = state.workout_logs.filter((w) => w.workout_date === today);
  const todaySetsDone = todayWorkouts.reduce(
    (sum, w) => sum + w.sets_data.filter((s) => s.completed).length,
    0
  );
  const activeSplitKey =
    todayWorkouts[0]?.split_key ?? (todayScheduledSplit !== 'rest' ? todayScheduledSplit : '');
  const splitExercises = activeSplitKey
    ? state.exercises.filter((e) => e.split_key === activeSplitKey)
    : [];
  const completedExercisesCount = splitExercises.filter((ex) => {
    const log = todayWorkouts.find((w) => w.exercise_id === ex.id);
    return log && log.sets_data.length > 0 && log.sets_data.every((s) => s.completed);
  }).length;
  const todayWorkoutComplete =
    splitExercises.length > 0 && completedExercisesCount >= splitExercises.length;

  const todayNut = state.nutrition_logs.find((n) => n.log_date === today);
  const nutChecked = todayNut?.checked_item_ids.length ?? 0;
  const mealsDone = (todayNut?.checked_item_ids ?? []).filter((id) => id.startsWith('meal_')).length;
  const gainerOrSnackDone =
    (todayNut?.gainer_scoops ?? 0) > 0 || Boolean(todayNut?.protein_snacks?.trim());

  const isRestAndNoWorkout = todayScheduledSplit === 'rest' && todayWorkouts.length === 0;

  const rawQuests = isRestAndNoWorkout
    ? [
        {
          id: 'rest_meals',
          title: 'กินข้าวให้ครบ 3 มื้อหลัก',
          progress: Math.min(3, mealsDone),
          target: 3,
          xpReward: 40,
          gemReward: 15
        },
        {
          id: 'rest_protein',
          title: 'ชงเกนเนอร์ หรือเติมโปรตีนเสริม',
          progress: gainerOrSnackDone ? 1 : 0,
          target: 1,
          xpReward: 40,
          gemReward: 15
        },
        {
          id: 'rest_checklist',
          title: 'เก็บเช็กลิสต์สาย Bulk อย่างน้อย 4 ช่อง',
          progress: Math.min(4, nutChecked),
          target: 4,
          xpReward: 50,
          gemReward: 20
        }
      ]
    : [
        {
          id: 'w_sets',
          title: 'เล่นให้ครบอย่างน้อย 4 เซตวันนี้',
          progress: Math.min(4, todaySetsDone),
          target: 4,
          xpReward: 40,
          gemReward: 15
        },
        {
          id: 'w_full',
          title: `เล่นครบทุกท่า (${splitExercises.length || 4} ท่า)`,
          progress: Math.min(splitExercises.length || 4, completedExercisesCount),
          target: splitExercises.length || 4,
          xpReward: 60,
          gemReward: 20
        },
        {
          id: 'w_bulk',
          title: 'กิน & เช็กลิสต์สาย Bulk อย่างน้อย 3 ช่อง',
          progress: Math.min(3, nutChecked),
          target: 3,
          xpReward: 40,
          gemReward: 15
        }
      ];

  const dailyQuests: DailyQuest[] = rawQuests.map((q) => {
    const claimKey = `${today}_${q.id}`;
    return {
      ...q,
      claimKey,
      completed: q.progress >= q.target,
      claimed: game.claimed_quest_keys.includes(claimKey)
    };
  });

  const questsCompletedCount = dailyQuests.filter((q) => q.completed).length;

  // Mascot mood & message
  let mascotMood: GameSummary['mascotMood'] = 'idle';
  let mascotMessage = 'พร้อมลุยหรือยัง Bro? กดเล่นสักเซตหรือติ๊กมื้อแรกเลย!';
  if (todayWorkoutComplete || questsCompletedCount === 3) {
    mascotMood = 'celebrating';
    mascotMessage = 'โหดมาก Bro! วันนี้เก็บภารกิจครบ ไฟสตรีคไม่ดับแน่นอน!';
  } else if (todaySetsDone > 0 || nutChecked > 0) {
    mascotMood = 'cheering';
    mascotMessage = `กำลังมาแรง! เหลืออีกนิดเดียวจะได้โบนัสภารกิจวันนี้แล้ว`;
  }

  // Duolingo-style Milestone Path (7 nodes from day 1 -> target 55 kg)
  const latestW =
    state.weight_logs[state.weight_logs.length - 1]?.weight_kg ?? state.settings.start_weight;
  const gained = Number((latestW - state.settings.start_weight).toFixed(1));
  const totalSessions = heatmap.totalWorkouts;
  const targetMin = state.settings.target_weight_min;
  const targetMax = state.settings.target_weight_max;

  const milestones: Array<{
    id: string;
    title: string;
    subtitle: string;
    done: boolean;
    icon: PathNode['icon'];
  }> = [
    {
      id: 'm_start',
      title: 'ก้าวแรกในห้อง',
      subtitle: 'เล่นหรือบันทึกการกินวันแรก',
      done: activeDaysCount >= 1,
      icon: 'dumbbell'
    },
    {
      id: 'm_streak3',
      title: 'ติดเครื่อง 3 วัน',
      subtitle: 'สตรีคต่อเนื่อง 3 วัน',
      done: streak >= 3 || activeDaysCount >= 3,
      icon: 'flame'
    },
    {
      id: 'm_week1',
      title: 'จบสัปดาห์แรก',
      subtitle: 'เล่นครบ 4 เซสชัน',
      done: totalSessions >= 4,
      icon: 'dumbbell'
    },
    {
      id: 'm_gain1',
      title: 'น้ำหนักขยับ +1 กก.',
      subtitle: `จาก ${state.settings.start_weight} กก. ขึ้น +1.0 กก.`,
      done: gained >= 1.0,
      icon: 'scale'
    },
    {
      id: 'm_sessions12',
      title: 'วินัยเหล็ก 3 สัปดาห์',
      subtitle: 'เล่นสะสม 12 เซสชัน',
      done: totalSessions >= 12,
      icon: 'utensils'
    },
    {
      id: 'm_target_min',
      title: `พิชิตเป้าแรก ${targetMin} กก.`,
      subtitle: `น้ำหนักถึง ${targetMin} กก.`,
      done: latestW >= targetMin,
      icon: 'trophy'
    },
    {
      id: 'm_target_max',
      title: `Bulk Titan ${targetMax} กก.`,
      subtitle: `ถึงเป้าหมายสูงสุด ${targetMax} กก.`,
      done: latestW >= targetMax,
      icon: 'trophy'
    }
  ];

  let foundCurrent = false;
  const pathNodes: PathNode[] = milestones.map((m) => {
    if (m.done) {
      return { id: m.id, title: m.title, subtitle: m.subtitle, status: 'done', icon: m.icon };
    }
    if (!foundCurrent) {
      foundCurrent = true;
      return { id: m.id, title: m.title, subtitle: m.subtitle, status: 'current', icon: m.icon };
    }
    return { id: m.id, title: m.title, subtitle: m.subtitle, status: 'locked', icon: m.icon };
  });

  return {
    totalXp,
    level,
    rankTitle: rankForLevel(level),
    xpInLevel,
    xpForNextLevel,
    levelProgressPct,
    gems,
    streak,
    streakFreezes: game.streak_freezes,
    todayActive,
    yesterdayCanFreeze,
    yesterdayDate,
    dailyQuests,
    questsCompletedCount,
    todayWorkoutComplete,
    todayAlreadyCelebrated: game.celebrated_dates.includes(today),
    mascotMood,
    mascotMessage,
    pathNodes
  };
}
