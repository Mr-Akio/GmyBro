import { addDays, formatLocalDate } from './date';
import type {
  AppSettings,
  Exercise,
  GameState,
  GmyBroState,
  NutritionChecklistItem,
  NutritionLog,
  ProgramSplit,
  WeightLog,
  WorkoutLog
} from './types';

export const DEFAULT_GAME_STATE: GameState = {
  streak_freezes: 1,
  frozen_dates: [],
  gems_spent: 0,
  claimed_quest_keys: [],
  celebrated_dates: []
};

export const DEFAULT_SPLITS: ProgramSplit[] = [
  { key: 'upper_a', title: 'Upper A', subtitle: 'อก, ไหล่, หลังแขน', badge: 'จันทร์', duration: '~25 นาที', weekdays: [1] },
  { key: 'lower_a', title: 'Lower A', subtitle: 'ต้นขา, ก้น, น่อง', badge: 'อังคาร', duration: '~25 นาที', weekdays: [2] },
  { key: 'upper_b', title: 'Upper B', subtitle: 'หลัง, หน้าแขน, อก', badge: 'พฤหัส', duration: '~25 นาที', weekdays: [4] },
  { key: 'lower_b', title: 'Lower B', subtitle: 'ขา, แกนกลางลำตัว', badge: 'ศุกร์', duration: '~25 นาที', weekdays: [5] }
];

export const DEFAULT_SETTINGS: AppSettings = {
  start_weight: 45,
  target_weight_min: 50,
  target_weight_max: 55,
  default_rest_seconds: 90,
  height_cm: 170,
  age: 22,
  sex: 'male',
  activity_multiplier: 1.5,
  bulk_surplus_kcal: 350,
  protein_per_kg: 1.8,
  program_splits: DEFAULT_SPLITS,
  game_state: { ...DEFAULT_GAME_STATE }
};

export const DEFAULT_EXERCISES: Exercise[] = [
  // Upper A (จันทร์)
  {
    id: 'pushups',
    split_key: 'upper_a',
    sort_order: 1,
    name_en: 'Push-ups',
    name_th: 'วิดพื้น',
    muscle_group: 'อก, ไหล่, หลังแขน',
    metric_type: 'reps',
    per_side: false,
    target_sets: 4,
    target_min: 8,
    target_max: 12,
    tiers: [
      'วิดพื้นวางเข่า (Knee Push-ups)',
      'วิดพื้นปกติ (Push-ups)',
      'วิดพื้นสะพายเป้ (Backpack Push-ups)'
    ],
    current_tier_index: 1,
    notes: 'ลงช้า 3 วิ ดันขึ้นเต็มแรง ถ้ายากไปวางเข่าแตะพื้นก่อน'
  },
  {
    id: 'pike_pushups',
    split_key: 'upper_a',
    sort_order: 2,
    name_en: 'Pike Push-ups',
    name_th: 'วิดพื้นโด่งสะโพกทรงตัว V',
    muscle_group: 'หัวไหล่',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 6,
    target_max: 10,
    tiers: [
      'Incline Pike Push-ups (มือวางบนเตียง)',
      'Pike Push-ups (พื้นราบ)',
      'Elevated Pike Push-ups (เท้าพาดเตียง)'
    ],
    current_tier_index: 1,
    notes: 'เน้นหัวไหล่ หย่อนศีรษะลงช้าๆ 3 วิ'
  },
  {
    id: 'bench_dips',
    split_key: 'upper_a',
    sort_order: 3,
    name_en: 'Bench Dips',
    name_th: 'วางมือขอบเตียง แล้วย่อตัวขึ้น-ลง',
    muscle_group: 'หลังแขน',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 10,
    target_max: 12,
    tiers: ['Bench Dips (งอเข่า)', 'Bench Dips (ขาเหยียดตรง)', 'Bench Dips (วางเป้บนตัก)'],
    current_tier_index: 0,
    notes: 'เน้นหลังแขน กดศอกไปด้านหลังไม่กางออก'
  },
  {
    id: 'plank',
    split_key: 'upper_a',
    sort_order: 4,
    name_en: 'Plank',
    name_th: 'แพลงก์',
    muscle_group: 'แกนกลางลำตัว',
    metric_type: 'hold_seconds',
    per_side: false,
    target_sets: 3,
    target_min: 45,
    target_max: 45,
    tiers: ['Plank วางเข่า (30-45 วิ)', 'Plank ปกติ (45 วิ)', 'Plank สะพายเป้ / แตะไหล่สลับ'],
    current_tier_index: 1,
    notes: 'เกร็งท้องและก้น ไม่ให้หลังแอ่น'
  },
  // Lower A (อังคาร)
  {
    id: 'squats',
    split_key: 'lower_a',
    sort_order: 1,
    name_en: 'Squats',
    name_th: 'สควอท',
    muscle_group: 'ต้นขา, ก้น',
    metric_type: 'reps',
    per_side: false,
    target_sets: 4,
    target_min: 15,
    target_max: 15,
    tiers: [
      'Box Squats (แตะขอบเตียง)',
      'Bodyweight Squats (ลงช้า 3 วิ)',
      'Backpack Squats (สะพายเป้ใส่ขวดน้ำ)'
    ],
    current_tier_index: 1,
    notes: 'ลงช้าๆ 3 วิ ดันขึ้นเร็ว'
  },
  {
    id: 'reverse_lunges',
    split_key: 'lower_a',
    sort_order: 2,
    name_en: 'Reverse Lunges',
    name_th: 'ก้าวขาไปหลังแล้วย่อ',
    muscle_group: 'ต้นขา, ก้น',
    metric_type: 'reps',
    per_side: true,
    target_sets: 3,
    target_min: 10,
    target_max: 10,
    tiers: [
      'Reverse Lunges (จับกำแพงช่วยทรงตัว)',
      'Reverse Lunges ปกติ',
      'Backpack Reverse Lunges'
    ],
    current_tier_index: 1,
    notes: 'นับ 10 ครั้งต่อข้าง ลงช้า 3 วิ'
  },
  {
    id: 'glute_bridges',
    split_key: 'lower_a',
    sort_order: 3,
    name_en: 'Glute Bridges',
    name_th: 'นอนหงายชันเข่า ยกสะโพก',
    muscle_group: 'ก้น, ต้นขาหลัง',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 15,
    target_max: 15,
    tiers: [
      'Glute Bridges ปกติ',
      'Glute Bridges (บีบก้นค้าง 1-2 วิ)',
      'Weighted Glute Bridges (วางเป้บนสะโพก)'
    ],
    current_tier_index: 1,
    notes: 'บีบก้นค้างไว้ 1 วิ ด้านบนทุกครั้ง'
  },
  {
    id: 'calf_raises',
    split_key: 'lower_a',
    sort_order: 4,
    name_en: 'Calf Raises',
    name_th: 'ยืนเขย่งปลายเท้า',
    muscle_group: 'น่อง',
    metric_type: 'reps',
    per_side: false,
    target_sets: 4,
    target_min: 20,
    target_max: 20,
    tiers: [
      'Two-Leg Calf Raises (พื้นราบ)',
      'Elevated Calf Raises (เหยียบขอบหนังสือ/ขั้นบันได)',
      'Single-Leg Calf Raises'
    ],
    current_tier_index: 0,
    notes: 'ขึ้นสุด-ลงสุด ไม่เด้งเร็วเกินไป'
  },
  // Upper B (พฤหัส)
  {
    id: 'doorframe_rows',
    split_key: 'upper_b',
    sort_order: 1,
    name_en: 'Doorframe Rows',
    name_th: 'ยืนจับขอบประตู เอนตัวแล้วดึงอกเข้า',
    muscle_group: 'หลัง, หน้าแขน',
    metric_type: 'reps',
    per_side: false,
    target_sets: 4,
    target_min: 12,
    target_max: 15,
    tiers: [
      'Doorframe Rows (ยืนตรงเอนน้อย)',
      'Doorframe Rows (เอนตัวลึก)',
      'Single-Arm Doorframe Rows'
    ],
    current_tier_index: 1,
    notes: 'ค่อยๆ ดึงและผ่อนตัวช้าๆ 3 วิ จะโดนกล้ามหลังเต็มๆ'
  },
  {
    id: 'towel_lat_pulldown',
    split_key: 'upper_b',
    sort_order: 2,
    name_en: 'Towel Lat Pulldown',
    name_th: 'นอนคว่ำ จับผ้าขนหนูตึงๆ ดึงเข้าหาอก',
    muscle_group: 'หลังปีก, สะบัก',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 12,
    target_max: 15,
    tiers: [
      'Towel Lat Pulldown ปกติ',
      'Towel Lat Pulldown (บีบสะบักค้าง 2 วิ)',
      'Superman Towel Pulldown'
    ],
    current_tier_index: 0,
    notes: 'ดึงผ้าให้ตึงตลอดเวลา บีบสะบักเข้าหากัน'
  },
  {
    id: 'diamond_pushups',
    split_key: 'upper_b',
    sort_order: 3,
    name_en: 'Diamond Push-ups',
    name_th: 'วิดพื้นมือชิดรูปเพชร',
    muscle_group: 'หลังแขน, อกใน',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 6,
    target_max: 10,
    tiers: [
      'Diamond Push-ups วางเข่า',
      'Diamond Push-ups ปกติ',
      'Diamond Push-ups สะพายเป้'
    ],
    current_tier_index: 0,
    notes: 'วางเข่าได้ถ้ายังไม่ไหว เน้นลงช้า 3 วิ'
  },
  {
    id: 'backpack_bicep_curls',
    split_key: 'upper_b',
    sort_order: 4,
    name_en: 'Backpack Bicep Curls',
    name_th: 'เอาขวดน้ำใส่กระเป๋าเป้ แล้วยืนพับแขนยก',
    muscle_group: 'หน้าแขน',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 12,
    target_max: 12,
    tiers: [
      'Backpack Curls (ขวดน้ำ 2-3 ขวด)',
      'Backpack Curls (เพิ่มขวดน้ำ 4-5 ขวด)',
      'Backpack Hammer / Slow 3s Curls'
    ],
    current_tier_index: 0,
    notes: 'ล็อกข้อศอกแนบลำตัว ไม่เหวี่ยงตัวช่วย'
  },
  // Lower B (ศุกร์)
  {
    id: 'bulgarian_split_squats',
    split_key: 'lower_b',
    sort_order: 1,
    name_en: 'Bulgarian Split Squats',
    name_th: 'พาดหลังเท้าบนขอบเตียง แล้วย่อขาหน้า',
    muscle_group: 'หน้าขา, ก้น',
    metric_type: 'reps',
    per_side: true,
    target_sets: 3,
    target_min: 8,
    target_max: 10,
    tiers: [
      'Split Squats พื้นราบ',
      'Bulgarian Split Squats (พาดขอบเตียง)',
      'Backpack Bulgarian Split Squats'
    ],
    current_tier_index: 1,
    notes: 'โดนหน้าขากับก้นหนักมาก ลงช้า 3 วิ ต่อข้าง'
  },
  {
    id: 'single_leg_glute_bridge',
    split_key: 'lower_b',
    sort_order: 2,
    name_en: 'Single-Leg Glute Bridge',
    name_th: 'นอนหงายยกสะโพกทีละข้าง',
    muscle_group: 'ก้น, ต้นขาหลัง',
    metric_type: 'reps',
    per_side: true,
    target_sets: 3,
    target_min: 10,
    target_max: 10,
    tiers: [
      'Glute Bridge สองขา',
      'Single-Leg Glute Bridge',
      'Elevated Single-Leg Glute Bridge'
    ],
    current_tier_index: 1,
    notes: 'บีบก้นค้างด้านบน 1 วิ ต่อข้าง'
  },
  {
    id: 'wall_sit',
    split_key: 'lower_b',
    sort_order: 3,
    name_en: 'Wall Sit',
    name_th: 'พิงกำแพงนั่งยองเข่า 90 องศา',
    muscle_group: 'หน้าขา',
    metric_type: 'hold_seconds',
    per_side: false,
    target_sets: 3,
    target_min: 45,
    target_max: 45,
    tiers: ['Wall Sit (30 วิ)', 'Wall Sit (45 วิ)', 'Wall Sit (60 วิ / วางเป้บนตัก)'],
    current_tier_index: 1,
    notes: 'หลังแนบกำแพง เข่าทำมุม 90 องศา'
  },
  {
    id: 'lying_leg_raises',
    split_key: 'lower_b',
    sort_order: 4,
    name_en: 'Lying Leg Raises',
    name_th: 'นอนหงายยกขาตรงขึ้น-ลง',
    muscle_group: 'หน้าท้องล่าง',
    metric_type: 'reps',
    per_side: false,
    target_sets: 3,
    target_min: 12,
    target_max: 12,
    tiers: [
      'Lying Knee Raises (งอเข่า)',
      'Lying Leg Raises (ขาตรง)',
      'Slow 3s Negative Leg Raises'
    ],
    current_tier_index: 1,
    notes: 'กดหลังล่างติดพื้น ลดขาลงช้าๆ 3 วิ ไม่ให้ส้นเท้ากระแทกพื้น'
  }
];

export const DEFAULT_CHECKLIST_ITEMS: NutritionChecklistItem[] = [
  { id: 'meal_breakfast', label: 'กินข้าวเช้า', item_type: 'boolean', sort_order: 1, active: true },
  { id: 'meal_lunch', label: 'กินข้าวเที่ยง', item_type: 'boolean', sort_order: 2, active: true },
  { id: 'meal_dinner', label: 'กินข้าวเย็น', item_type: 'boolean', sort_order: 3, active: true },
  {
    id: 'gainer',
    label: 'ชงเกนเนอร์ (BAAM MASS SOY XXXXL)',
    item_type: 'scoops',
    sort_order: 4,
    active: true
  }
];

export function createInitialState(): GmyBroState {
  return {
    settings: { ...DEFAULT_SETTINGS },
    exercises: structuredClone(DEFAULT_EXERCISES),
    checklist_items: structuredClone(DEFAULT_CHECKLIST_ITEMS),
    workout_logs: [],
    nutrition_logs: [],
    weight_logs: [],
    sync: {
      apiBaseUrl: import.meta.env.VITE_API_URL ?? '',
      token: '',
      localGeminiKey: '',
      lastSyncedAt: null,
      pendingSync: false
    }
  };
}

/**
 * Generates sample 2-week history for portfolio showcase / testing.
 */
export function createDemoData(base: GmyBroState): GmyBroState {
  const today = formatLocalDate();
  const workout_logs: WorkoutLog[] = [];
  const nutrition_logs: NutritionLog[] = [];
  const weight_logs: WeightLog[] = [];

  for (let i = 14; i >= 1; i--) {
    const d = addDays(today, -i);
    const dt = new Date(`${d}T12:00:00`);
    const day = dt.getDay();

    const checked = ['meal_breakfast', 'meal_lunch', 'meal_dinner'];
    let scoops = 0;
    if (i % 3 !== 0) {
      checked.push('gainer');
      scoops = 2;
    }

    nutrition_logs.push({
      log_date: d,
      checked_item_ids: checked,
      gainer_scoops: scoops,
      protein_snacks: i % 2 === 0 ? 'ไข่ต้ม 2 ฟอง, กล้วยหอม 1 ลูก' : 'นมถั่วเหลือง 1 กล่อง',
      estimated_kcal: 3 * 550 + scoops * 550 + (i % 2 === 0 ? 250 : 140),
      estimated_protein_g: 3 * 20 + scoops * 23 + (i % 2 === 0 ? 14 : 7),
      estimated_carbs_g: 3 * 65 + scoops * 105,
      estimated_fat_g: 3 * 16 + scoops * 3,
      ai_entries: [],
      ai_tip: '',
      updated_at: `${d}T21:00:00.000Z`
    });

    const split =
      day === 1 ? 'upper_a' : day === 2 ? 'lower_a' : day === 4 ? 'upper_b' : day === 5 ? 'lower_b' : null;
    if (split) {
      for (const ex of base.exercises.filter((e) => e.split_key === split)) {
        const val = ex.target_max;
        workout_logs.push({
          id: `${d}_${ex.id}`,
          workout_date: d,
          split_key: split,
          exercise_id: ex.id,
          tier_index: ex.current_tier_index,
          tier_name: ex.tiers[ex.current_tier_index] ?? ex.name_en,
          sets_data: Array.from({ length: ex.target_sets }, (_, idx) => ({
            set_number: idx + 1,
            value: val,
            completed: true
          })),
          fatigue: i <= 7 && ex.id === 'pushups' ? 'easy' : 'good',
          completed_at: `${d}T19:30:00.000Z`,
          updated_at: `${d}T19:30:00.000Z`
        });
      }
    }
  }

  const weightPoints = [
    { offset: -14, kg: 45.0, note: 'เริ่มต้นสาย Bulk' },
    { offset: -10, kg: 45.4, note: 'ชั่งเช้าหลังตื่น' },
    { offset: -6, kg: 45.8, note: 'กินครบ + เกนเนอร์' },
    { offset: -2, kg: 46.2, note: 'ขึ้นช้าๆ แต่มั่นคง' }
  ];

  for (const wp of weightPoints) {
    const d = addDays(today, wp.offset);
    weight_logs.push({
      id: `wt_${d}`,
      log_date: d,
      weight_kg: wp.kg,
      note: wp.note,
      updated_at: `${d}T07:30:00.000Z`
    });
  }

  return {
    ...base,
    workout_logs,
    nutrition_logs,
    weight_logs
  };
}
