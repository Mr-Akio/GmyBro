import type { AppSettings, NutritionChecklistItem, NutritionLog, WeightLog } from './types';

export interface BulkTargets {
  bmr: number;
  tdee: number;
  targetKcal: number;
  targetProteinG: number;
  targetCarbsG: number;
  targetFatG: number;
}

/**
 * Mifflin-St Jeor equation + Bulk surplus and protein target.
 */
export function calculateBulkTargets(settings: AppSettings, currentWeightKg: number): BulkTargets {
  const w = Math.max(30, currentWeightKg || settings.start_weight);
  const h = Math.max(120, settings.height_cm || 170);
  const a = Math.max(12, settings.age || 22);
  const sexOffset = settings.sex === 'female' ? -161 : 5;

  const bmr = Math.round(10 * w + 6.25 * h - 5 * a + sexOffset);
  const tdee = Math.round(bmr * (settings.activity_multiplier || 1.5));
  const targetKcal = tdee + (settings.bulk_surplus_kcal ?? 350);
  const targetProteinG = Math.round(w * (settings.protein_per_kg || 1.8));
  const targetFatG = Math.round((targetKcal * 0.25) / 9);
  const remainingKcal = Math.max(0, targetKcal - targetProteinG * 4 - targetFatG * 9);
  const targetCarbsG = Math.round(remainingKcal / 4);

  return { bmr, tdee, targetKcal, targetProteinG, targetCarbsG, targetFatG };
}

function estimateExtraChecklistItem(label: string): {
  kcal: number;
  proteinG: number;
  carbsG: number;
  fatG: number;
} {
  const lower = label.toLowerCase();
  if (lower.includes('ไข่') || lower.includes('egg')) {
    return { kcal: 150, proteinG: 13, carbsG: 2, fatG: 10 };
  }
  if (
    lower.includes('ไก่') ||
    lower.includes('อก') ||
    lower.includes('ปลา') ||
    lower.includes('ทูน่า') ||
    lower.includes('เนื้อ') ||
    lower.includes('หมู')
  ) {
    return { kcal: 220, proteinG: 28, carbsG: 4, fatG: 9 };
  }
  if (lower.includes('นม') || lower.includes('ถั่ว') || lower.includes('เต้าหู้') || lower.includes('โยเกิร์ต')) {
    return { kcal: 160, proteinG: 11, carbsG: 15, fatG: 6 };
  }
  if (lower.includes('เวย์') || lower.includes('whey')) {
    return { kcal: 130, proteinG: 24, carbsG: 4, fatG: 2 };
  }
  return { kcal: 200, proteinG: 14, carbsG: 20, fatG: 7 };
}

/**
 * Estimates fallback kcal/protein when user taps checklist items offline without AI.
 * If AI/logged meal entries already exist for the day, returns those totals directly.
 */
export function estimateDayIntake(
  log: NutritionLog,
  checklistItems: NutritionChecklistItem[] = []
): {
  kcal: number;
  proteinG: number;
  carbsG: number;
  fatG: number;
  isAi: boolean;
} {
  if ((log.estimated_kcal ?? 0) > 0 || (log.ai_entries?.length ?? 0) > 0) {
    return {
      kcal: log.estimated_kcal ?? 0,
      proteinG: log.estimated_protein_g ?? 0,
      carbsG: log.estimated_carbs_g ?? 0,
      fatG: log.estimated_fat_g ?? 0,
      isAi: true
    };
  }

  let kcal = 0;
  let proteinG = 0;
  let carbsG = 0;
  let fatG = 0;

  const itemMap = new Map(checklistItems.map((i) => [i.id, i]));
  for (const id of log.checked_item_ids) {
    if (id === 'gainer') continue;
    if (id.startsWith('meal_')) {
      kcal += 550;
      proteinG += 20;
      carbsG += 65;
      fatG += 16;
    } else {
      const item = itemMap.get(id);
      const est = estimateExtraChecklistItem(item?.label ?? id);
      kcal += est.kcal;
      proteinG += est.proteinG;
      carbsG += est.carbsG;
      fatG += est.fatG;
    }
  }

  const gainerScoops = log.gainer_scoops || 0;
  kcal += gainerScoops * 550;
  proteinG += gainerScoops * 23;
  carbsG += gainerScoops * 105;
  fatG += gainerScoops * 3;
  return { kcal, proteinG, carbsG, fatG, isAi: false };
}

export interface WeightPaceStats {
  currentWeight: number;
  gainedFromStart: number;
  weeklyRateKg: number | null;
  weeksToMinTarget: number | null;
  weeksToMaxTarget: number | null;
  isStagnant: boolean;
  advice: string;
}

export function calculateWeightPace(
  logs: WeightLog[],
  settings: AppSettings
): WeightPaceStats {
  const sorted = [...logs].sort((a, b) => a.log_date.localeCompare(b.log_date));
  const currentWeight = sorted[sorted.length - 1]?.weight_kg ?? settings.start_weight;
  const gainedFromStart = Number((currentWeight - settings.start_weight).toFixed(1));

  if (sorted.length < 2) {
    return {
      currentWeight,
      gainedFromStart,
      weeklyRateKg: null,
      weeksToMinTarget: null,
      weeksToMaxTarget: null,
      isStagnant: false,
      advice: 'บันทึกน้ำหนักอย่างน้อย 2 ครั้ง (ห่างกัน 3+ วัน) เพื่อคำนวณความเร็วในการเพิ่มน้ำหนัก'
    };
  }

  const first = sorted[0];
  const last = sorted[sorted.length - 1];
  const msSpan =
    new Date(`${last.log_date}T00:00:00`).getTime() -
    new Date(`${first.log_date}T00:00:00`).getTime();
  const daysSpan = Math.max(1, msSpan / (1000 * 60 * 60 * 24));

  if (daysSpan < 3) {
    return {
      currentWeight,
      gainedFromStart,
      weeklyRateKg: null,
      weeksToMinTarget: null,
      weeksToMaxTarget: null,
      isStagnant: false,
      advice: 'บันทึกน้ำหนักต่อเนื่องอีกนิด เพื่อคำนวณอัตราเพิ่มต่อสัปดาห์'
    };
  }

  const weeklyRateKg = Number((((last.weight_kg - first.weight_kg) / daysSpan) * 7).toFixed(2));
  const weeksToMinTarget =
    weeklyRateKg > 0.05 && currentWeight < settings.target_weight_min
      ? Math.ceil((settings.target_weight_min - currentWeight) / weeklyRateKg)
      : null;
  const weeksToMaxTarget =
    weeklyRateKg > 0.05 && currentWeight < settings.target_weight_max
      ? Math.ceil((settings.target_weight_max - currentWeight) / weeklyRateKg)
      : null;

  const isStagnant = daysSpan >= 14 && weeklyRateKg <= 0.08 && currentWeight < settings.target_weight_min;
  let advice = 'ความเร็วกำลังดี! กินครบ 3 มื้อ + เกนเนอร์ต่อเนื่องได้เลย';
  if (currentWeight >= settings.target_weight_min) {
    advice = 'ถึงเป้าหมายขั้นต่ำแล้ว! คงวินัยปั้นกล้ามเนื้อต่อไปสู่เป้าสูงสุด';
  } else if (isStagnant) {
    advice = 'น้ำหนักขึ้นช้าหรือเริ่มนิ่ง ลองเพิ่มเกนเนอร์ +1 สกู๊ป หรือเพิ่มไข่ต้ม/กล้วย +250 kcal/วัน';
  } else if (weeklyRateKg > 0.7) {
    advice = 'น้ำหนักขึ้นเร็วมาก เน้นโปรตีนและฝึกให้ถึงจุดล้าเพื่อไม่ให้ลงพุง';
  }

  return {
    currentWeight,
    gainedFromStart,
    weeklyRateKg,
    weeksToMinTarget,
    weeksToMaxTarget,
    isStagnant,
    advice
  };
}

export function calculateBackpackKg(
  bottles600ml: number,
  bottles1500ml: number,
  emptyBagKg: number = 0.5
): number {
  const total = emptyBagKg + Math.max(0, bottles600ml) * 0.6 + Math.max(0, bottles1500ml) * 1.5;
  return Number(total.toFixed(1));
}

/**
 * Converts AI-recommended daily protein items into Daily Bulk Checklist items while
 * preserving the 3 core meal IDs (meal_breakfast/lunch/dinner) and scoop-tracked 'gainer'.
 */
export function buildChecklistFromAiProteinList(proteinList: string[]): NutritionChecklistItem[] {
  const baseMeals: NutritionChecklistItem[] = [
    { id: 'meal_breakfast', label: 'กินข้าวเช้า', item_type: 'boolean', sort_order: 1, active: true },
    { id: 'meal_lunch', label: 'กินข้าวเที่ยง', item_type: 'boolean', sort_order: 2, active: true },
    { id: 'meal_dinner', label: 'กินข้าวเย็น', item_type: 'boolean', sort_order: 3, active: true }
  ];

  const extras: NutritionChecklistItem[] = [];
  let hasGainerSlot = false;
  let order = 4;

  for (const raw of proteinList) {
    const label = raw.trim();
    if (!label) continue;
    const lower = label.toLowerCase();
    const isShake =
      lower.includes('เกนเนอร์') ||
      lower.includes('gainer') ||
      lower.includes('baam') ||
      lower.includes('เวย์') ||
      lower.includes('whey') ||
      lower.includes('สกู๊ป') ||
      lower.includes('scoop');

    if (isShake && !hasGainerSlot) {
      hasGainerSlot = true;
      extras.push({
        id: 'gainer',
        label,
        item_type: 'scoops',
        sort_order: order++,
        active: true
      });
    } else {
      extras.push({
        id: `ai_prot_${extras.length + 1}`,
        label,
        item_type: 'boolean',
        sort_order: order++,
        active: true
      });
    }
  }

  return [...baseMeals, ...extras];
}
