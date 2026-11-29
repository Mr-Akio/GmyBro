<script lang="ts">
  import { slide } from 'svelte/transition';
  import {
    Camera,
    Check,
    Edit3,
    ImagePlus,
    Loader2,
    Minus,
    Plus,
    RotateCcw,
    Scale,
    Sparkles,
    Trash2,
    Utensils,
    Zap,
    X
  } from 'lucide-svelte';
  import { analyzeMealWithAi } from '../lib/api';
  import { playCheckPop, vibrate } from '../lib/audio';
  import { calculateBulkTargets, estimateDayIntake } from '../lib/calculators';
  import { formatLocalDate } from '../lib/date';
  import { compressFoodImage, type CompressedImage } from '../lib/image';
  import {
    appState,
    saveNutritionDay,
    saveWeightLog,
    showToast,
    triggerXpBurst,
    updateChecklistItems
  } from '../lib/store';
  import type { AiMealItem, NutritionChecklistItem, NutritionLog } from '../lib/types';

  const today = formatLocalDate();
  let selectedDate = $state(today);

  const dayLog = $derived<NutritionLog>(
    $appState.nutrition_logs.find((n) => n.log_date === selectedDate) ?? {
      log_date: selectedDate,
      checked_item_ids: [],
      gainer_scoops: 0,
      protein_snacks: '',
      estimated_kcal: 0,
      estimated_protein_g: 0,
      estimated_carbs_g: 0,
      estimated_fat_g: 0,
      ai_entries: [],
      ai_tip: '',
      updated_at: ''
    }
  );

  // Latest body weight for Mifflin-St Jeor calculation
  const latestWeight = $derived(
    $appState.weight_logs[$appState.weight_logs.length - 1]?.weight_kg ??
      $appState.settings.start_weight
  );
  const targets = $derived(calculateBulkTargets($appState.settings, latestWeight));
  const intake = $derived(estimateDayIntake(dayLog, $appState.checklist_items));
  const kcalPct = $derived(Math.min(100, Math.round((intake.kcal / Math.max(1, targets.targetKcal)) * 100)));
  const proteinPct = $derived(
    Math.min(100, Math.round((intake.proteinG / Math.max(1, targets.targetProteinG)) * 100))
  );

  // Top Food Logging Mode Switcher: Quick Log (default immediate) | AI Photo/Text Scan
  let logMode = $state<'quick' | 'ai'>('quick');

  // Gemini AI Meal Analyzer (Text + Photo)
  let mealPrompt = $state('');
  let attachedPhoto = $state<CompressedImage | null>(null);
  let portionScale = $state<number>(1);
  let analyzingMeal = $state(false);
  let aiError = $state('');

  // Quick Manual Meal / Rice + Snack Entry (instant offline-safe logging)
  let quickMealName = $state('');
  let quickMealKcal = $state('');
  let quickSavedNotice = $state('');
  let lastLoadedDate = $state('');
  let snacksDraft = $state('');

  $effect(() => {
    if (selectedDate !== lastLoadedDate) {
      lastLoadedDate = selectedDate;
      snacksDraft = dayLog.protein_snacks;
      quickSavedNotice = '';
    }
  });

  const QUICK_FOOD_PRESETS: Array<{ label: string; badge: string; item: AiMealItem; markMealSlot?: boolean }> = [
    {
      label: 'ข้าว+กับข้าว 1 จาน',
      badge: '~550',
      item: { name: 'ข้าว+กับข้าว 1 จาน', kcal: 550, protein_g: 22, carbs_g: 68, fat_g: 18 },
      markMealSlot: true
    },
    {
      label: 'ไข่ต้ม 2 ฟอง',
      badge: '~150',
      item: { name: 'ไข่ต้ม 2 ฟอง', kcal: 150, protein_g: 13, carbs_g: 2, fat_g: 10 }
    },
    {
      label: 'อกไก่เซเว่น',
      badge: '~165',
      item: { name: 'อกไก่เซเว่น', kcal: 165, protein_g: 31, carbs_g: 2, fat_g: 3 }
    },
    {
      label: 'นมถั่วเหลือง',
      badge: '~150',
      item: { name: 'นมถั่วเหลือง 1 กล่อง', kcal: 150, protein_g: 10, carbs_g: 16, fat_g: 5 }
    },
    {
      label: 'กล้วยหอม 1 ลูก',
      badge: '~105',
      item: { name: 'กล้วยหอม 1 ลูก', kcal: 105, protein_g: 1, carbs_g: 27, fat_g: 0 }
    }
  ];

  function sumEntries(entries: AiMealItem[]) {
    return entries.reduce(
      (acc, cur) => ({
        kcal: acc.kcal + Math.max(0, Math.round(cur.kcal || 0)),
        protein_g: acc.protein_g + Math.max(0, Math.round(cur.protein_g || 0)),
        carbs_g: acc.carbs_g + Math.max(0, Math.round(cur.carbs_g || 0)),
        fat_g: acc.fat_g + Math.max(0, Math.round(cur.fat_g || 0))
      }),
      { kcal: 0, protein_g: 0, carbs_g: 0, fat_g: 0 }
    );
  }

  function inferQuickMacros(name: string, manualKcal?: number): AiMealItem {
    const lower = name.toLowerCase();
    let estKcal = manualKcal && manualKcal > 0 ? Math.round(manualKcal) : 0;
    let protein = 14;
    let carbs = 45;
    let fat = 12;

    if (!estKcal) {
      if (lower.includes('ข้าว') || lower.includes('ก๋วยเตี๋ยว') || lower.includes('ผัด') || lower.includes('ราด') || lower.includes('จาน')) {
        estKcal = 550;
        protein = 22;
        carbs = 70;
        fat = 18;
      } else if (lower.includes('ไข่')) {
        estKcal = 150;
        protein = 13;
        carbs = 2;
        fat = 10;
      } else if (lower.includes('ไก่') || lower.includes('ปลา') || lower.includes('ทูน่า')) {
        estKcal = 190;
        protein = 28;
        carbs = 4;
        fat = 6;
      } else if (lower.includes('เกนเนอร์') || lower.includes('gainer')) {
        estKcal = 550;
        protein = 23;
        carbs = 105;
        fat = 3;
      } else {
        estKcal = 250;
        protein = 12;
        carbs = 30;
        fat = 8;
      }
    } else {
      protein = Math.max(5, Math.round((estKcal * 0.18) / 4));
      fat = Math.max(2, Math.round((estKcal * 0.25) / 9));
      carbs = Math.max(5, Math.round((estKcal - protein * 4 - fat * 9) / 4));
    }

    return {
      name,
      kcal: estKcal,
      protein_g: protein,
      carbs_g: carbs,
      fat_g: fat
    };
  }

  function addQuickMealEntry(item: AiMealItem, markMealSlot: boolean = false) {
    const seedChecklistEntries: AiMealItem[] = [];
    if ((dayLog.ai_entries?.length ?? 0) === 0 && intake.kcal > 0) {
      seedChecklistEntries.push({
        name: 'มื้อจากเช็กลิสต์ก่อนหน้า',
        kcal: intake.kcal,
        protein_g: intake.proteinG,
        carbs_g: intake.carbsG,
        fat_g: intake.fatG
      });
    }

    const nextEntries = [...seedChecklistEntries, ...(dayLog.ai_entries ?? []), item];
    const totals = sumEntries(nextEntries);
    const nextIds = [...dayLog.checked_item_ids];

    if (markMealSlot) {
      const mealSlots = ['meal_breakfast', 'meal_lunch', 'meal_dinner'];
      const nextUnticked = mealSlots.find((id) => !nextIds.includes(id));
      if (nextUnticked) nextIds.push(nextUnticked);
    }

    const nextSnackText = snacksDraft.trim()
      ? `${snacksDraft.trim()}, ${item.name}`
      : item.name;
    snacksDraft = nextSnackText;

    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: nextIds,
      gainer_scoops: dayLog.gainer_scoops,
      protein_snacks: nextSnackText,
      estimated_kcal: totals.kcal,
      estimated_protein_g: totals.protein_g,
      estimated_carbs_g: totals.carbs_g,
      estimated_fat_g: totals.fat_g,
      ai_entries: nextEntries,
      ai_tip: dayLog.ai_tip
    });

    playCheckPop(true);
    vibrate(25);
    triggerXpBurst(`+${item.kcal} kcal`);
    const msg = `บันทึก "${item.name}" (+${item.kcal} kcal) แล้ว`;
    quickSavedNotice = msg;
    showToast(msg, 'success');
    setTimeout(() => {
      if (quickSavedNotice === msg) quickSavedNotice = '';
    }, 3000);
  }

  function submitQuickMealForm() {
    const trimmedName = quickMealName.trim();
    if (!trimmedName) {
      playCheckPop(false);
      showToast('กรุณาพิมพ์ชื่ออาหารหรือของเสริมก่อนกดบันทึก', 'warning');
      return;
    }
    const manualKcalNum = Number(quickMealKcal);
    const item = inferQuickMacros(
      trimmedName,
      Number.isFinite(manualKcalNum) && manualKcalNum > 0 ? manualKcalNum : undefined
    );
    const looksLikeMainMeal =
      trimmedName.includes('ข้าว') ||
      trimmedName.includes('ก๋วยเตี๋ยว') ||
      trimmedName.includes('มื้อ');

    addQuickMealEntry(item, looksLikeMainMeal);
    quickMealName = '';
    quickMealKcal = '';
  }

  async function handlePhotoSelected(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    aiError = '';
    try {
      attachedPhoto = await compressFoodImage(file);
      portionScale = 1;
      logMode = 'ai';
      playCheckPop(true);
      vibrate(25);
    } catch (err) {
      aiError = err instanceof Error ? err.message : 'ไม่สามารถโหลดรูปภาพได้';
    } finally {
      input.value = '';
    }
  }

  function clearAttachedPhoto() {
    attachedPhoto = null;
    portionScale = 1;
  }

  async function handleAnalyzeMeal() {
    const text = mealPrompt.trim();
    if ((!text && !attachedPhoto) || analyzingMeal) return;
    analyzingMeal = true;
    aiError = '';
    try {
      const res = await analyzeMealWithAi({
        state: $appState,
        text,
        imageBase64: attachedPhoto?.base64,
        imageMimeType: attachedPhoto?.mimeType,
        currentWeightKg: latestWeight,
        targetKcal: targets.targetKcal,
        targetProteinG: targets.targetProteinG
      });

      const scale = attachedPhoto ? portionScale : 1;
      const scaledItems = (res.items ?? []).map((item) => ({
        ...item,
        name: scale !== 1 ? `${item.name} (${scale}x)` : item.name,
        kcal: Math.round(item.kcal * scale),
        protein_g: Math.round(item.protein_g * scale),
        carbs_g: Math.round(item.carbs_g * scale),
        fat_g: Math.round(item.fat_g * scale)
      }));

      const mergedIds = Array.from(
        new Set([...dayLog.checked_item_ids, ...(res.matched_checklist_ids ?? [])])
      );
      const nextScoops = dayLog.gainer_scoops + Math.max(0, res.gainer_scoops_delta || 0);
      if (nextScoops > 0 && !mergedIds.includes('gainer')) {
        mergedIds.push('gainer');
      }

      const nextEntries = [...(dayLog.ai_entries ?? []), ...scaledItems];
      const baseTotals =
        (dayLog.ai_entries?.length ?? 0) > 0
          ? {
              kcal: dayLog.estimated_kcal,
              protein_g: dayLog.estimated_protein_g,
              carbs_g: dayLog.estimated_carbs_g,
              fat_g: dayLog.estimated_fat_g
            }
          : { kcal: 0, protein_g: 0, carbs_g: 0, fat_g: 0 };

      const addedKcal = Math.round((res.total_kcal || 0) * scale);
      saveNutritionDay({
        log_date: selectedDate,
        checked_item_ids: mergedIds,
        gainer_scoops: nextScoops,
        protein_snacks: snacksDraft,
        estimated_kcal: baseTotals.kcal + addedKcal,
        estimated_protein_g: baseTotals.protein_g + Math.round((res.total_protein_g || 0) * scale),
        estimated_carbs_g: baseTotals.carbs_g + Math.round((res.total_carbs_g || 0) * scale),
        estimated_fat_g: baseTotals.fat_g + Math.round((res.total_fat_g || 0) * scale),
        ai_entries: nextEntries,
        ai_tip: res.bulk_tip || dayLog.ai_tip || ''
      });

      mealPrompt = '';
      attachedPhoto = null;
      portionScale = 1;
      playCheckPop(true);
      vibrate(35);
      triggerXpBurst(`+${addedKcal} kcal`);
      showToast(`AI คำนวณเสร็จแล้ว (+${addedKcal} kcal)`, 'success');
    } catch (err) {
      playCheckPop(false);
      aiError = err instanceof Error ? err.message : 'คำนวณอาหารไม่สำเร็จ';
    } finally {
      analyzingMeal = false;
    }
  }

  function removeSingleEntry(index: number) {
    const nextEntries = (dayLog.ai_entries ?? []).filter((_, idx) => idx !== index);
    const totals = sumEntries(nextEntries);
    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: dayLog.checked_item_ids,
      gainer_scoops: dayLog.gainer_scoops,
      protein_snacks: snacksDraft,
      estimated_kcal: totals.kcal,
      estimated_protein_g: totals.protein_g,
      estimated_carbs_g: totals.carbs_g,
      estimated_fat_g: totals.fat_g,
      ai_entries: nextEntries,
      ai_tip: nextEntries.length === 0 ? '' : dayLog.ai_tip
    });
    playCheckPop(false);
    showToast('ลบรายการอาหารแล้ว', 'info');
  }

  function clearAiMealsForDay() {
    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: dayLog.checked_item_ids,
      gainer_scoops: dayLog.gainer_scoops,
      protein_snacks: snacksDraft,
      estimated_kcal: 0,
      estimated_protein_g: 0,
      estimated_carbs_g: 0,
      estimated_fat_g: 0,
      ai_entries: [],
      ai_tip: ''
    });
    playCheckPop(false);
    showToast('ล้างรายการที่คำนวณวันนี้แล้ว', 'info');
  }

  function toggleChecklistItem(item: NutritionChecklistItem) {
    const exists = dayLog.checked_item_ids.includes(item.id);
    const nextIds = exists
      ? dayLog.checked_item_ids.filter((id) => id !== item.id)
      : [...dayLog.checked_item_ids, item.id];

    let scoops = dayLog.gainer_scoops;
    if (item.item_type === 'scoops' && !exists && scoops === 0) {
      scoops = 2;
    }

    // If user already has logged meal entries and checks a meal item, add an offline meal entry
    // so the calorie progress bar moves visibly instead of staying static.
    const hasLoggedEntries = (dayLog.ai_entries?.length ?? 0) > 0;
    if (!exists && hasLoggedEntries && item.id.startsWith('meal_')) {
      const mealEntry: AiMealItem = {
        name: item.label,
        kcal: 550,
        protein_g: 20,
        carbs_g: 65,
        fat_g: 16
      };
      const nextEntries = [...(dayLog.ai_entries ?? []), mealEntry];
      const totals = sumEntries(nextEntries);
      saveNutritionDay({
        log_date: selectedDate,
        checked_item_ids: nextIds,
        gainer_scoops: scoops,
        protein_snacks: snacksDraft,
        estimated_kcal: totals.kcal,
        estimated_protein_g: totals.protein_g,
        estimated_carbs_g: totals.carbs_g,
        estimated_fat_g: totals.fat_g,
        ai_entries: nextEntries,
        ai_tip: dayLog.ai_tip
      });
      playCheckPop(true);
      vibrate(25);
      triggerXpBurst('+15 XP');
      showToast(`เช็ก "${item.label}" แล้ว (+550 kcal · +15 XP)`, 'success');
      return;
    }

    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: nextIds,
      gainer_scoops: scoops,
      protein_snacks: snacksDraft
    });
    playCheckPop(!exists);
    vibrate(25);
    if (!exists) {
      triggerXpBurst('+15 XP');
      showToast(`เช็ก "${item.label}" แล้ว (+15 XP)`, 'success');
    } else {
      showToast(`เอาติ๊ก "${item.label}" ออกแล้ว`, 'info');
    }
  }

  function changeScoops(delta: number) {
    const prevScoops = dayLog.gainer_scoops;
    const nextScoops = Math.max(0, prevScoops + delta);
    if (nextScoops === prevScoops) return;

    const gainerItem = $appState.checklist_items.find((i) => i.item_type === 'scoops');
    let nextIds = [...dayLog.checked_item_ids];
    if (gainerItem) {
      if (nextScoops > 0 && !nextIds.includes(gainerItem.id)) {
        nextIds.push(gainerItem.id);
      } else if (nextScoops === 0) {
        nextIds = nextIds.filter((id) => id !== gainerItem.id);
      }
    }

    // Keep calorie totals in sync when user already has logged meals today
    if ((dayLog.ai_entries?.length ?? 0) > 0) {
      const actualDelta = nextScoops - prevScoops;
      let nextEntries = [...(dayLog.ai_entries ?? [])];
      if (actualDelta > 0) {
        nextEntries.push({
          name: `เกนเนอร์ +${actualDelta} สกู๊ป`,
          kcal: actualDelta * 550,
          protein_g: actualDelta * 23,
          carbs_g: actualDelta * 105,
          fat_g: actualDelta * 3
        });
      } else {
        const lastGainerIdx = nextEntries.findLastIndex((e) => e.name.includes('เกนเนอร์'));
        if (lastGainerIdx >= 0) {
          nextEntries = nextEntries.filter((_, idx) => idx !== lastGainerIdx);
        }
      }
      const totals = sumEntries(nextEntries);
      saveNutritionDay({
        log_date: selectedDate,
        checked_item_ids: nextIds,
        gainer_scoops: nextScoops,
        protein_snacks: snacksDraft,
        estimated_kcal: totals.kcal,
        estimated_protein_g: totals.protein_g,
        estimated_carbs_g: totals.carbs_g,
        estimated_fat_g: totals.fat_g,
        ai_entries: nextEntries,
        ai_tip: dayLog.ai_tip
      });
    } else {
      saveNutritionDay({
        log_date: selectedDate,
        checked_item_ids: nextIds,
        gainer_scoops: nextScoops,
        protein_snacks: snacksDraft
      });
    }

    playCheckPop(delta > 0);
    vibrate(20);
    if (delta > 0) triggerXpBurst('+10 XP');
    showToast(`เกนเนอร์ ${nextScoops} สกู๊ป (~${nextScoops * 550} kcal)`, 'info');
  }

  // Checklist Item Editor
  let editingChecklist = $state(false);
  let newItemLabel = $state('');

  function addChecklistItem() {
    const label = newItemLabel.trim();
    if (!label) return;
    const next: NutritionChecklistItem[] = [
      ...$appState.checklist_items,
      {
        id: `custom_${Date.now()}`,
        label,
        item_type: 'boolean',
        sort_order: $appState.checklist_items.length + 1,
        active: true
      }
    ];
    updateChecklistItems(next);
    newItemLabel = '';
    playCheckPop(true);
    showToast(`เพิ่มช่อง "${label}" ในเช็กลิสต์แล้ว`, 'success');
  }

  function removeChecklistItem(id: string) {
    updateChecklistItems($appState.checklist_items.filter((i) => i.id !== id));
    playCheckPop(false);
    showToast('ลบรายการเช็กลิสต์แล้ว', 'info');
  }

  // Weight Log Form
  let weightInput = $state(45.0);
  let weightNote = $state('');
  let weightSavedMsg = $state('');

  $effect(() => {
    weightInput = latestWeight;
  });

  function submitWeight() {
    if (weightInput < 25 || weightInput > 250) {
      playCheckPop(false);
      showToast('กรุณาใส่น้ำหนักระหว่าง 25–250 กก.', 'warning');
      return;
    }
    saveWeightLog({
      log_date: selectedDate,
      weight_kg: Number(weightInput),
      note: weightNote
    });
    weightNote = '';
    weightSavedMsg = `บันทึกน้ำหนัก ${Number(weightInput).toFixed(1)} กก. แล้ว`;
    playCheckPop(true);
    vibrate(30);
    triggerXpBurst('+25 XP');
    showToast(weightSavedMsg, 'success');
    setTimeout(() => (weightSavedMsg = ''), 2600);
  }

  const activeItems = $derived(
    $appState.checklist_items.filter((i) => i.active).sort((a, b) => a.sort_order - b.sort_order)
  );
  const completedItems = $derived(
    activeItems.filter((i) => dayLog.checked_item_ids.includes(i.id)).length
  );
  const remainingKcal = $derived(Math.max(0, targets.targetKcal - intake.kcal));
</script>

<div class="space-y-4 pb-28">
  <!-- Smart Bulk Macro Dashboard + Top Quick/AI Food Logger -->
  <section class="gb-card p-4">
    <div class="flex items-start justify-between gap-2">
      <div>
        <div class="flex items-center gap-1.5 text-xs font-semibold text-emerald-400">
          <Sparkles class="h-3.5 w-3.5" aria-hidden="true" />
          <span>Smart Bulk (เป้า +{($appState.settings.bulk_surplus_kcal ?? 350)} kcal)</span>
        </div>
        <div class="mt-1.5 flex flex-wrap items-baseline gap-2">
          <span class="text-3xl font-black tracking-tight tabular-nums text-white transition-all">
            {intake.kcal.toLocaleString()}
          </span>
          <span class="text-xs font-medium tabular-nums text-zinc-400">
            / {targets.targetKcal.toLocaleString()} kcal
          </span>
        </div>
      </div>

      <span class="shrink-0 rounded-lg border border-white/[0.08] bg-white/[0.04] px-2 py-1 text-[11px] font-medium text-zinc-300">
        {intake.isAi ? 'ยอดรวมที่จดวันนี้' : 'ประมาณจากเช็กลิสต์'}
      </span>
    </div>

    <!-- Macro Summary Grid -->
    <div class="mt-3 grid grid-cols-3 gap-2">
      <div class="gb-inset p-2.5">
        <div class="text-[11px] text-zinc-400">โปรตีน</div>
        <div class="mt-0.5 text-sm font-extrabold tabular-nums text-cyan-300">
          {intake.proteinG}<span class="text-[11px] font-normal text-zinc-400">/{targets.targetProteinG}g</span>
        </div>
      </div>
      <div class="gb-inset p-2.5">
        <div class="text-[11px] text-zinc-400">คาร์บ</div>
        <div class="mt-0.5 text-sm font-extrabold tabular-nums text-zinc-100">
          {intake.carbsG}<span class="text-[11px] font-normal text-zinc-400">/{targets.targetCarbsG}g</span>
        </div>
      </div>
      <div class="gb-inset p-2.5">
        <div class="text-[11px] text-zinc-400">ไขมัน</div>
        <div class="mt-0.5 text-sm font-extrabold tabular-nums text-zinc-100">
          {intake.fatG}<span class="text-[11px] font-normal text-zinc-400">/{targets.targetFatG}g</span>
        </div>
      </div>
    </div>

    <!-- Progress Bars -->
    <div class="mt-3 space-y-2.5">
      <div>
        <div class="mb-1 flex justify-between text-[11px] text-zinc-300">
          <span>พลังงาน ({kcalPct}%)</span>
          <span class="tabular-nums {remainingKcal === 0 ? 'font-bold text-emerald-400' : 'text-zinc-400'}">
            {remainingKcal === 0 ? 'ครบเป้าแล้ว!' : `ขาดอีก ${remainingKcal.toLocaleString()} kcal`}
          </span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-zinc-800/90">
          <div
            class="h-full rounded-full bg-emerald-500 transition-all duration-300"
            style={`width: ${kcalPct}%`}
          ></div>
        </div>
      </div>

      <div>
        <div class="mb-1 flex justify-between text-[11px] text-zinc-300">
          <span>โปรตีน ({proteinPct}%)</span>
          <span class="tabular-nums text-zinc-400">
            เหลืออีก {Math.max(0, targets.targetProteinG - intake.proteinG)} g
          </span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-zinc-800/90">
          <div
            class="h-full rounded-full bg-cyan-400 transition-all duration-300"
            style={`width: ${proteinPct}%`}
          ></div>
        </div>
      </div>
    </div>

    <!-- Segmented Toggle: Quick Log vs AI Photo Scanner (right above the fold!) -->
    <div class="mt-4 border-t border-white/[0.08] pt-3.5">
      <div
        role="tablist"
        aria-label="วิธีบันทึกอาหาร"
        class="grid grid-cols-2 gap-1.5 rounded-xl bg-[#070709] p-1 border border-white/[0.06]"
      >
        <button
          type="button"
          role="tab"
          aria-selected={logMode === 'quick'}
          onclick={() => (logMode = 'quick')}
          class="flex min-h-[38px] items-center justify-center gap-1.5 rounded-lg text-xs font-bold transition {logMode ===
          'quick'
            ? 'bg-emerald-500 text-zinc-950 shadow'
            : 'text-zinc-400 hover:text-zinc-200'}"
        >
          <Zap class="h-3.5 w-3.5" aria-hidden="true" />
          <span>บันทึกมื้อด่วน</span>
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={logMode === 'ai'}
          onclick={() => (logMode = 'ai')}
          class="flex min-h-[38px] items-center justify-center gap-1.5 rounded-lg text-xs font-bold transition {logMode ===
          'ai'
            ? 'bg-cyan-400 text-zinc-950 shadow'
            : 'text-zinc-400 hover:text-zinc-200'}"
        >
          <Camera class="h-3.5 w-3.5" aria-hidden="true" />
          <span>ถ่ายรูป / AI</span>
        </button>
      </div>

      {#if logMode === 'quick'}
        <div class="mt-3 space-y-2.5" transition:slide={{ duration: 150 }}>
          <div class="flex flex-wrap gap-1.5">
            {#each QUICK_FOOD_PRESETS as preset (preset.label)}
              <button
                type="button"
                onclick={() => addQuickMealEntry(preset.item, preset.markMealSlot)}
                class="flex min-h-[38px] items-center gap-1.5 rounded-xl border border-white/[0.08] bg-[#1c1e24] px-3 py-1.5 text-xs font-semibold text-zinc-100 transition hover:border-emerald-500/45 hover:text-emerald-300 active:scale-95"
              >
                <Plus class="h-3.5 w-3.5 text-emerald-400" aria-hidden="true" />
                <span>{preset.label}</span>
                <span class="text-[10px] tabular-nums text-zinc-400">{preset.badge}</span>
              </button>
            {/each}
          </div>

          <div class="flex gap-2">
            <input
              id="quick-meal-name"
              type="text"
              bind:value={quickMealName}
              onkeydown={(e) => e.key === 'Enter' && submitQuickMealForm()}
              placeholder="พิมพ์สิ่งที่กิน เช่น ข้าวผัดหมู 1 จาน..."
              class="min-h-[44px] flex-1 rounded-xl border border-white/10 bg-[#070709] px-3 py-2 text-sm text-white placeholder:text-zinc-500"
            />
            <input
              type="number"
              inputmode="numeric"
              bind:value={quickMealKcal}
              onkeydown={(e) => e.key === 'Enter' && submitQuickMealForm()}
              placeholder="kcal"
              aria-label="แคลอรี่โดยประมาณ (ไม่ใส่ก็ได้)"
              class="min-h-[44px] w-20 rounded-xl border border-white/10 bg-[#070709] px-2 py-2 text-center text-sm tabular-nums text-white placeholder:text-zinc-500"
            />
            <button
              type="button"
              onclick={submitQuickMealForm}
              class="gb-btn-primary shrink-0 px-4 text-xs"
            >
              บันทึก
            </button>
          </div>

          {#if quickSavedNotice}
            <div class="flex items-center gap-1.5 rounded-xl border border-emerald-500/35 bg-emerald-500/10 px-3 py-2 text-xs font-semibold text-emerald-300">
              <Check class="h-3.5 w-3.5 stroke-[3]" aria-hidden="true" />
              <span>{quickSavedNotice}</span>
            </div>
          {/if}
        </div>
      {:else}
        <div class="mt-3" transition:slide={{ duration: 150 }}>
          <div class="flex items-center justify-between gap-2">
            <label for="ai-meal-input" class="text-xs font-semibold text-zinc-200">
              ถ่ายรูปอาหาร หรือพิมพ์เมนูให้ Gemini AI คำนวณ
            </label>
            <div class="flex shrink-0 items-center gap-2">
              <label class="gb-btn-secondary flex items-center gap-1.5 px-3 text-xs text-cyan-300">
                <Camera class="h-4 w-4" aria-hidden="true" />
                <span>ถ่ายรูป</span>
                <input
                  type="file"
                  accept="image/*"
                  capture="environment"
                  onchange={handlePhotoSelected}
                  class="hidden"
                />
              </label>
              <label class="gb-btn-secondary flex items-center gap-1.5 px-3 text-xs text-zinc-200">
                <ImagePlus class="h-4 w-4" aria-hidden="true" />
                <span>อัลบั้ม</span>
                <input
                  type="file"
                  accept="image/*"
                  onchange={handlePhotoSelected}
                  class="hidden"
                />
              </label>
            </div>
          </div>

          {#if attachedPhoto}
            <div class="gb-inset mt-3 flex items-center gap-3 border-cyan-500/30 p-2.5">
              <div class="relative shrink-0">
                <img
                  src={attachedPhoto.previewDataUrl}
                  alt="อาหารที่เลือก"
                  class="h-16 w-16 rounded-xl object-cover"
                />
                <button
                  type="button"
                  onclick={clearAttachedPhoto}
                  class="absolute -top-2 -right-2 flex h-7 w-7 items-center justify-center rounded-full bg-rose-500 text-white shadow-md"
                  aria-label="ลบรูปอาหารที่แนบ"
                >
                  <X class="h-3.5 w-3.5" aria-hidden="true" />
                </button>
              </div>
              <div class="flex-1 text-xs">
                <div class="font-bold text-cyan-300">แนบรูปอาหารแล้ว</div>
                <div class="mt-1.5 flex flex-wrap items-center gap-1.5">
                  <span class="text-[11px] text-zinc-400">สัดส่วน:</span>
                  {#each [0.5, 1, 1.5, 2] as sc}
                    <button
                      type="button"
                      onclick={() => (portionScale = sc)}
                      class="min-h-[32px] rounded-lg px-2.5 text-xs font-bold tabular-nums transition {portionScale === sc
                        ? 'bg-cyan-400 text-zinc-950'
                        : 'bg-zinc-800 text-zinc-300'}"
                    >
                      {sc}x
                    </button>
                  {/each}
                </div>
              </div>
            </div>
          {/if}

          <div class="mt-2.5 flex gap-2">
            <input
              id="ai-meal-input"
              type="text"
              bind:value={mealPrompt}
              onkeydown={(e) => e.key === 'Enter' && handleAnalyzeMeal()}
              placeholder={attachedPhoto
                ? 'โน้ตเพิ่ม เช่น ข้าวพิเศษ, ไข่ 2 ฟอง'
                : 'เช่น ข้าวมันไก่ + ไข่ต้ม 2 ฟอง'}
              class="min-h-[44px] flex-1 rounded-xl border border-white/10 bg-[#070709] px-3 py-2 text-sm text-white placeholder:text-zinc-500"
            />
            <button
              type="button"
              disabled={analyzingMeal || (!mealPrompt.trim() && !attachedPhoto)}
              onclick={handleAnalyzeMeal}
              class="gb-btn-primary flex shrink-0 items-center gap-1.5 px-4 text-xs disabled:opacity-45"
            >
              {#if analyzingMeal}
                <Loader2 class="h-4 w-4 animate-spin" aria-hidden="true" />
                <span>กำลังคิด...</span>
              {:else}
                <Sparkles class="h-4 w-4" aria-hidden="true" />
                <span>คำนวณ</span>
              {/if}
            </button>
          </div>

          {#if aiError}
            <p role="alert" class="mt-2.5 rounded-xl border border-rose-500/30 bg-rose-500/15 px-3 py-2.5 text-xs text-rose-200">
              {aiError}
            </p>
          {/if}
        </div>
      {/if}

      {#if (dayLog.ai_entries?.length ?? 0) > 0}
        <div class="gb-inset mt-3 space-y-2 p-3 text-xs">
          <div class="flex items-center justify-between text-[11px] font-semibold text-zinc-300">
            <span>มื้อที่บันทึกวันนี้ ({dayLog.ai_entries.length} รายการ)</span>
            <button
              type="button"
              onclick={clearAiMealsForDay}
              class="flex min-h-[28px] items-center gap-1 rounded-lg px-2 text-zinc-400 transition hover:bg-rose-500/10 hover:text-rose-300"
            >
              <RotateCcw class="h-3 w-3" aria-hidden="true" />
              <span>ล้างทั้งหมด</span>
            </button>
          </div>
          <div class="space-y-1.5">
            {#each dayLog.ai_entries as item, idx (`${item.name}_${idx}`)}
              <div class="flex items-center justify-between gap-2 rounded-lg bg-white/[0.03] px-2.5 py-2">
                <div class="min-w-0 flex-1">
                  <div class="truncate font-medium text-zinc-100">{item.name}</div>
                  <div class="text-[11px] tabular-nums text-zinc-400">
                    P {item.protein_g}g · C {item.carbs_g}g · F {item.fat_g}g
                  </div>
                </div>
                <div class="flex shrink-0 items-center gap-2">
                  <span class="font-mono text-xs font-bold tabular-nums text-emerald-300">
                    {item.kcal} kcal
                  </span>
                  <button
                    type="button"
                    onclick={() => removeSingleEntry(idx)}
                    class="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-400 hover:bg-rose-500/15 hover:text-rose-300"
                    aria-label={`ลบรายการ ${item.name}`}
                  >
                    <X class="h-3.5 w-3.5" aria-hidden="true" />
                  </button>
                </div>
              </div>
            {/each}
          </div>
          {#if dayLog.ai_tip}
            <div class="border-t border-white/[0.06] pt-2 text-[11px] leading-relaxed text-amber-300">
              AI Coach: {dayLog.ai_tip}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </section>

  <!-- Daily Bulk Checklist -->
  <section class="gb-card p-4">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2.5">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400">
          <Utensils class="h-5 w-5" aria-hidden="true" />
        </div>
        <div>
          <h1 class="text-base font-bold text-white">เช็กลิสต์สาย Bulk</h1>
          <p class="text-xs tabular-nums text-zinc-400">
            ทำครบแล้ว <strong class="text-emerald-400">{completedItems}/{activeItems.length}</strong> ช่อง
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <input
          type="date"
          bind:value={selectedDate}
          max={today}
          aria-label="เลือกวันที่บันทึกโภชนาการ"
          class="min-h-[40px] rounded-xl border border-white/10 bg-[#0b0c0e] px-2.5 py-1.5 text-xs text-zinc-200"
        />
        <button
          type="button"
          onclick={() => (editingChecklist = !editingChecklist)}
          class="flex h-10 w-10 items-center justify-center rounded-xl border transition {editingChecklist
            ? 'border-emerald-500/50 bg-emerald-500/15 text-emerald-300'
            : 'border-white/10 bg-[#1c1e24] text-zinc-300'}"
          aria-label="แก้ไขรายการเช็กลิสต์"
        >
          <Edit3 class="h-4 w-4" aria-hidden="true" />
        </button>
      </div>
    </div>

    <div class="mt-4 space-y-2.5">
      {#each activeItems as item (item.id)}
        {@const checked = dayLog.checked_item_ids.includes(item.id)}
        <div
          class="flex min-h-[54px] items-center justify-between gap-2 rounded-xl border px-3.5 py-2.5 transition {checked
            ? 'border-emerald-500/45 bg-emerald-500/10'
            : 'border-white/[0.06] bg-[#0b0c0e]'}"
        >
          <button
            type="button"
            onclick={() => toggleChecklistItem(item)}
            aria-pressed={checked}
            class="flex min-h-[40px] flex-1 items-center gap-3 text-left active:opacity-80"
          >
            <div
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg border transition {checked
                ? 'border-emerald-400 bg-emerald-500 text-zinc-950 scale-105'
                : 'border-zinc-600 bg-zinc-900 text-transparent'}"
            >
              <Check class="h-4 w-4 stroke-[3]" aria-hidden="true" />
            </div>
            <span class="text-sm font-semibold {checked ? 'text-white' : 'text-zinc-200'}">
              {item.label}
            </span>
          </button>

          {#if item.item_type === 'scoops'}
            <div class="flex items-center gap-2">
              <button
                type="button"
                onclick={() => changeScoops(-1)}
                class="flex h-11 w-11 items-center justify-center rounded-xl bg-zinc-800 text-zinc-100 active:scale-95"
                aria-label="ลดจำนวนสกู๊ปเกนเนอร์"
              >
                <Minus class="h-4 w-4" aria-hidden="true" />
              </button>
              <span class="min-w-[54px] text-center text-xs font-bold tabular-nums text-emerald-300">
                {dayLog.gainer_scoops} สกู๊ป
              </span>
              <button
                type="button"
                onclick={() => changeScoops(1)}
                class="flex h-11 w-11 items-center justify-center rounded-xl bg-zinc-800 text-zinc-100 active:scale-95"
                aria-label="เพิ่มจำนวนสกู๊ปเกนเนอร์"
              >
                <Plus class="h-4 w-4" aria-hidden="true" />
              </button>
            </div>
          {:else if editingChecklist}
            <button
              type="button"
              onclick={() => removeChecklistItem(item.id)}
              class="flex h-10 w-10 items-center justify-center rounded-xl text-rose-400 hover:bg-rose-500/15"
              aria-label={`ลบ ${item.label}`}
            >
              <Trash2 class="h-4 w-4" aria-hidden="true" />
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if editingChecklist}
      <div class="mt-3 flex gap-2 border-t border-white/[0.08] pt-3">
        <input
          type="text"
          bind:value={newItemLabel}
          onkeydown={(e) => e.key === 'Enter' && addChecklistItem()}
          placeholder="เพิ่มรายการเช็กลิสต์ใหม่..."
          class="min-h-[44px] flex-1 rounded-xl border border-white/10 bg-[#070709] px-3 py-2 text-sm text-white placeholder:text-zinc-500"
        />
        <button
          type="button"
          onclick={addChecklistItem}
          class="gb-btn-primary px-4 text-xs"
        >
          เพิ่ม
        </button>
      </div>
    {/if}
  </section>

  <!-- Body Weight Log Card -->
  <section class="gb-card p-4">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2.5">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-cyan-500/15 text-cyan-400">
          <Scale class="h-5 w-5" aria-hidden="true" />
        </div>
        <div>
          <h2 class="text-base font-bold text-white">บันทึกน้ำหนักตัว</h2>
          <p class="text-xs tabular-nums text-zinc-400">
            เป้า {$appState.settings.start_weight} → {$appState.settings.target_weight_min}–{$appState.settings.target_weight_max} กก.
          </p>
        </div>
      </div>
      <div class="text-right">
        <div class="text-[11px] text-zinc-400">ล่าสุด</div>
        <div class="text-lg font-black tabular-nums text-cyan-300">{latestWeight.toFixed(1)} กก.</div>
      </div>
    </div>

    <div class="mt-4 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={() => (weightInput = Math.max(30, Number((weightInput - 0.1).toFixed(1))))}
          class="flex h-12 w-12 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-100 active:scale-95"
          aria-label="ลดน้ำหนัก 0.1 กิโลกรัม"
        >
          <Minus class="h-5 w-5" aria-hidden="true" />
        </button>
        <input
          type="number"
          step="0.1"
          bind:value={weightInput}
          aria-label="น้ำหนักตัวกิโลกรัม"
          class="h-12 w-24 rounded-xl border border-white/10 bg-[#070709] text-center text-xl font-black tabular-nums text-white"
        />
        <button
          type="button"
          onclick={() => (weightInput = Math.min(200, Number((weightInput + 0.1).toFixed(1))))}
          class="flex h-12 w-12 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-100 active:scale-95"
          aria-label="เพิ่มน้ำหนัก 0.1 กิโลกรัม"
        >
          <Plus class="h-5 w-5" aria-hidden="true" />
        </button>
      </div>

      <button
        type="button"
        onclick={submitWeight}
        class="flex h-12 flex-1 items-center justify-center rounded-xl bg-cyan-400 px-4 text-sm font-extrabold text-zinc-950 transition hover:bg-cyan-300 active:scale-95"
      >
        บันทึกน้ำหนัก
      </button>
    </div>

    <input
      type="text"
      bind:value={weightNote}
      placeholder="โน้ตสั้นๆ (เช่น ชั่งเช้าหลังตื่นนอน)"
      class="mt-3 min-h-[42px] w-full rounded-xl border border-white/10 bg-[#070709] px-3 py-2 text-xs text-zinc-200 placeholder:text-zinc-500"
    />

    {#if weightSavedMsg}
      <p class="mt-2 text-xs font-semibold text-emerald-400">{weightSavedMsg}</p>
    {/if}
  </section>
</div>
