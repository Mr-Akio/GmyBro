<script lang="ts">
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
    X
  } from 'lucide-svelte';
  import { analyzeMealWithAi } from '../lib/api';
  import { vibrate } from '../lib/audio';
  import { calculateBulkTargets, estimateDayIntake } from '../lib/calculators';
  import { formatLocalDate } from '../lib/date';
  import { compressFoodImage, type CompressedImage } from '../lib/image';
  import {
    appState,
    saveNutritionDay,
    saveWeightLog,
    updateChecklistItems
  } from '../lib/store';
  import type { NutritionChecklistItem, NutritionLog } from '../lib/types';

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
  const intake = $derived(estimateDayIntake(dayLog));
  const kcalPct = $derived(Math.min(100, Math.round((intake.kcal / Math.max(1, targets.targetKcal)) * 100)));
  const proteinPct = $derived(
    Math.min(100, Math.round((intake.proteinG / Math.max(1, targets.targetProteinG)) * 100))
  );

  // Gemini AI Meal Analyzer (Text + Photo)
  let mealPrompt = $state('');
  let attachedPhoto = $state<CompressedImage | null>(null);
  let portionScale = $state<number>(1);
  let analyzingMeal = $state(false);
  let aiError = $state('');

  async function handlePhotoSelected(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    aiError = '';
    try {
      attachedPhoto = await compressFoodImage(file);
      portionScale = 1;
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

      // If switching from offline rough estimate to AI, start from existing AI totals
      const baseKcal = (dayLog.ai_entries?.length ?? 0) > 0 ? dayLog.estimated_kcal : 0;
      const baseProt = (dayLog.ai_entries?.length ?? 0) > 0 ? dayLog.estimated_protein_g : 0;
      const baseCarbs = (dayLog.ai_entries?.length ?? 0) > 0 ? dayLog.estimated_carbs_g : 0;
      const baseFat = (dayLog.ai_entries?.length ?? 0) > 0 ? dayLog.estimated_fat_g : 0;

      saveNutritionDay({
        log_date: selectedDate,
        checked_item_ids: mergedIds,
        gainer_scoops: nextScoops,
        protein_snacks: snacksDraft,
        estimated_kcal: baseKcal + Math.round((res.total_kcal || 0) * scale),
        estimated_protein_g: baseProt + Math.round((res.total_protein_g || 0) * scale),
        estimated_carbs_g: baseCarbs + Math.round((res.total_carbs_g || 0) * scale),
        estimated_fat_g: baseFat + Math.round((res.total_fat_g || 0) * scale),
        ai_entries: [...(dayLog.ai_entries ?? []), ...scaledItems],
        ai_tip: res.bulk_tip || ''
      });

      mealPrompt = '';
      attachedPhoto = null;
      portionScale = 1;
      vibrate(35);
    } catch (err) {
      aiError = err instanceof Error ? err.message : 'คำนวณอาหารไม่สำเร็จ';
    } finally {
      analyzingMeal = false;
    }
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
  }

  let snacksDraft = $state('');
  $effect(() => {
    snacksDraft = dayLog.protein_snacks;
  });

  function toggleChecklistItem(item: NutritionChecklistItem) {
    const exists = dayLog.checked_item_ids.includes(item.id);
    const nextIds = exists
      ? dayLog.checked_item_ids.filter((id) => id !== item.id)
      : [...dayLog.checked_item_ids, item.id];

    let scoops = dayLog.gainer_scoops;
    if (item.item_type === 'scoops' && !exists && scoops === 0) {
      scoops = 2;
    }

    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: nextIds,
      gainer_scoops: scoops,
      protein_snacks: snacksDraft
    });
    vibrate(25);
  }

  function changeScoops(delta: number) {
    const nextScoops = Math.max(0, dayLog.gainer_scoops + delta);
    const gainerItem = $appState.checklist_items.find((i) => i.item_type === 'scoops');
    let nextIds = [...dayLog.checked_item_ids];
    if (gainerItem) {
      if (nextScoops > 0 && !nextIds.includes(gainerItem.id)) {
        nextIds.push(gainerItem.id);
      } else if (nextScoops === 0) {
        nextIds = nextIds.filter((id) => id !== gainerItem.id);
      }
    }

    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: nextIds,
      gainer_scoops: nextScoops,
      protein_snacks: snacksDraft
    });
  }

  function saveSnacks() {
    saveNutritionDay({
      log_date: selectedDate,
      checked_item_ids: dayLog.checked_item_ids,
      gainer_scoops: dayLog.gainer_scoops,
      protein_snacks: snacksDraft
    });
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
  }

  function removeChecklistItem(id: string) {
    updateChecklistItems($appState.checklist_items.filter((i) => i.id !== id));
  }

  // Weight Log Form
  let weightInput = $state(45.0);
  let weightNote = $state('');
  let weightSavedMsg = $state('');

  $effect(() => {
    weightInput = latestWeight;
  });

  function submitWeight() {
    if (weightInput < 25 || weightInput > 250) return;
    saveWeightLog({
      log_date: selectedDate,
      weight_kg: Number(weightInput),
      note: weightNote
    });
    weightNote = '';
    weightSavedMsg = 'บันทึกน้ำหนักแล้ว!';
    vibrate(30);
    setTimeout(() => (weightSavedMsg = ''), 2500);
  }

  const activeItems = $derived(
    $appState.checklist_items.filter((i) => i.active).sort((a, b) => a.sort_order - b.sort_order)
  );
  const completedItems = $derived(
    activeItems.filter((i) => dayLog.checked_item_ids.includes(i.id)).length
  );
</script>

<div class="space-y-4 pb-28">
  <!-- Smart Bulk Macro Progress + Gemini AI Calculator -->
  <section class="rounded-2xl border border-zinc-800 bg-zinc-900 p-4">
    <div class="flex items-start justify-between gap-2">
      <div>
        <div class="flex items-center gap-1.5 text-xs font-semibold text-emerald-400">
          <Sparkles class="h-3.5 w-3.5" />
          Smart Bulk Calculator (เป้า Bulk +{($appState.settings.bulk_surplus_kcal ?? 350)} kcal)
        </div>
        <div class="mt-1 flex items-baseline gap-2">
          <span class="text-2xl font-black text-white">{intake.kcal.toLocaleString()}</span>
          <span class="text-xs text-zinc-400">/ {targets.targetKcal.toLocaleString()} kcal</span>
          <span class="rounded-md bg-zinc-800 px-1.5 py-0.5 text-[10px] text-zinc-300">
            {intake.isAi ? 'คำนวณจาก Gemini AI' : 'ประมาณจากเช็กลิสต์'}
          </span>
        </div>
      </div>

      <div class="text-right text-xs">
        <div class="text-zinc-400">โปรตีน</div>
        <div class="font-extrabold text-cyan-300">{intake.proteinG} / {targets.targetProteinG} g</div>
      </div>
    </div>

    <!-- Progress Bars -->
    <div class="mt-3 grid grid-cols-2 gap-2.5">
      <div>
        <div class="mb-1 flex justify-between text-[10px] text-zinc-400">
          <span>พลังงาน ({kcalPct}%)</span>
          <span>ขาดอีก {Math.max(0, targets.targetKcal - intake.kcal)} kcal</span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-zinc-800">
          <div
            class="h-full rounded-full bg-emerald-500 transition-all"
            style={`width: ${kcalPct}%`}
          ></div>
        </div>
      </div>
      <div>
        <div class="mb-1 flex justify-between text-[10px] text-zinc-400">
          <span>โปรตีน ({proteinPct}%)</span>
          <span>C {intake.carbsG}g · F {intake.fatG}g</span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-zinc-800">
          <div
            class="h-full rounded-full bg-cyan-400 transition-all"
            style={`width: ${proteinPct}%`}
          ></div>
        </div>
      </div>
    </div>

    <!-- Gemini AI Input (Text + Photo Scanner) -->
    <div class="mt-4 border-t border-zinc-800 pt-3">
      <div class="flex items-center justify-between gap-2">
        <label for="ai-meal-input" class="block text-xs font-medium text-zinc-300">
          ถ่ายรูป หรือพิมพ์สิ่งที่กิน ให้ Gemini AI คำนวณแคลอรี่
        </label>
        <div class="flex shrink-0 items-center gap-1.5">
          <label class="flex cursor-pointer items-center gap-1 rounded-xl border border-zinc-700 bg-zinc-800 px-2.5 py-1.5 text-[11px] font-semibold text-cyan-300 active:scale-95">
            <Camera class="h-3.5 w-3.5" />
            ถ่ายรูป
            <input
              type="file"
              accept="image/*"
              capture="environment"
              onchange={handlePhotoSelected}
              class="hidden"
            />
          </label>
          <label class="flex cursor-pointer items-center gap-1 rounded-xl border border-zinc-700 bg-zinc-800 px-2.5 py-1.5 text-[11px] font-semibold text-zinc-300 active:scale-95">
            <ImagePlus class="h-3.5 w-3.5" />
            อัลบั้ม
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
        <div class="mt-2.5 flex items-center gap-3 rounded-xl border border-cyan-500/30 bg-zinc-950/80 p-2.5">
          <div class="relative shrink-0">
            <img
              src={attachedPhoto.previewDataUrl}
              alt="อาหารที่เลือก"
              class="h-16 w-16 rounded-lg object-cover"
            />
            <button
              type="button"
              onclick={clearAttachedPhoto}
              class="absolute -top-1.5 -right-1.5 flex h-5 w-5 items-center justify-center rounded-full bg-rose-500 text-white shadow"
              aria-label="ลบรูป"
            >
              <X class="h-3 w-3" />
            </button>
          </div>
          <div class="flex-1 text-xs">
            <div class="font-semibold text-cyan-300">แนบรูปอาหารแล้ว</div>
            <div class="mt-1 flex items-center gap-1">
              <span class="text-[11px] text-zinc-400">สัดส่วน:</span>
              {#each [0.5, 1, 1.5, 2] as sc}
                <button
                  type="button"
                  onclick={() => (portionScale = sc)}
                  class="rounded-lg px-2 py-0.5 text-[11px] font-bold {portionScale === sc
                    ? 'bg-cyan-400 text-zinc-950'
                    : 'bg-zinc-800 text-zinc-400'}"
                >
                  {sc}x
                </button>
              {/each}
            </div>
          </div>
        </div>
      {/if}

      <div class="mt-2 flex gap-2">
        <input
          id="ai-meal-input"
          type="text"
          bind:value={mealPrompt}
          onkeydown={(e) => e.key === 'Enter' && handleAnalyzeMeal()}
          placeholder={attachedPhoto
            ? 'โน้ตเพิ่ม (ถ้ามี) เช่น ข้าวพิเศษ, ไข่ 2 ฟอง'
            : 'เช่น ข้าวมันไก่ 1 จาน + ไข่ต้ม 2 ฟอง + เกนเนอร์ 2 สกู๊ป'}
          class="flex-1 rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2.5 text-sm text-white placeholder:text-zinc-500"
        />
        <button
          type="button"
          disabled={analyzingMeal || (!mealPrompt.trim() && !attachedPhoto)}
          onclick={handleAnalyzeMeal}
          class="flex shrink-0 items-center gap-1.5 rounded-xl bg-emerald-500 px-3.5 py-2.5 text-xs font-bold text-zinc-950 disabled:opacity-50 active:scale-95"
        >
          {#if analyzingMeal}
            <Loader2 class="h-4 w-4 animate-spin" />
            กำลังคิด...
          {:else}
            <Sparkles class="h-4 w-4" />
            คำนวณ
          {/if}
        </button>
      </div>

      {#if aiError}
        <p class="mt-2 rounded-xl bg-rose-500/15 px-3 py-2 text-xs text-rose-300">{aiError}</p>
      {/if}

      {#if (dayLog.ai_entries?.length ?? 0) > 0}
        <div class="mt-2.5 space-y-1.5 rounded-xl border border-zinc-800 bg-zinc-950/70 p-2.5 text-xs">
          <div class="flex items-center justify-between text-[11px] font-semibold text-zinc-400">
            <span>รายการที่ AI คำนวณวันนี้ ({dayLog.ai_entries.length})</span>
            <button
              type="button"
              onclick={clearAiMealsForDay}
              class="flex items-center gap-1 text-zinc-500 hover:text-rose-400"
            >
              <RotateCcw class="h-3 w-3" />
              ล้างยอด AI
            </button>
          </div>
          {#each dayLog.ai_entries as item, idx (`${item.name}_${idx}`)}
            <div class="flex items-center justify-between text-zinc-300">
              <span>{item.name}</span>
              <span class="font-mono text-[11px] text-emerald-300">
                {item.kcal} kcal · P {item.protein_g}g
              </span>
            </div>
          {/each}
          {#if dayLog.ai_tip}
            <div class="mt-1 border-t border-zinc-800 pt-1.5 text-[11px] text-amber-300">
              AI Coach: {dayLog.ai_tip}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </section>

  <!-- Daily Bulk Checklist -->
  <section class="rounded-2xl border border-zinc-800 bg-zinc-900 p-4">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/15 text-emerald-400">
          <Utensils class="h-5 w-5" />
        </div>
        <div>
          <h1 class="text-lg font-bold text-white">เช็กลิสต์สาย Bulk</h1>
          <p class="text-xs text-zinc-400">
            ทำครบแล้ว <span class="font-bold text-emerald-400">{completedItems}/{activeItems.length}</span> ช่อง
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <input
          type="date"
          bind:value={selectedDate}
          max={today}
          class="rounded-xl border border-zinc-700 bg-zinc-800 px-2.5 py-1.5 text-xs text-zinc-200"
        />
        <button
          type="button"
          onclick={() => (editingChecklist = !editingChecklist)}
          class="flex h-9 w-9 items-center justify-center rounded-xl border border-zinc-700 bg-zinc-800 text-zinc-300"
          title="แก้ไขรายการเช็กลิสต์"
        >
          <Edit3 class="h-4 w-4" />
        </button>
      </div>
    </div>

    <div class="mt-4 space-y-2.5">
      {#each activeItems as item (item.id)}
        {@const checked = dayLog.checked_item_ids.includes(item.id)}
        <div
          class="flex items-center justify-between gap-2 rounded-xl border px-3.5 py-3 transition {checked
            ? 'border-emerald-500/40 bg-emerald-500/10'
            : 'border-zinc-800 bg-zinc-950/60'}"
        >
          <button
            type="button"
            onclick={() => toggleChecklistItem(item)}
            class="flex flex-1 items-center gap-3 text-left"
          >
            <div
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg border transition {checked
                ? 'border-emerald-400 bg-emerald-500 text-zinc-950'
                : 'border-zinc-700 bg-zinc-900 text-transparent'}"
            >
              <Check class="h-4 w-4 stroke-[3]" />
            </div>
            <span class="text-sm font-semibold {checked ? 'text-white' : 'text-zinc-300'}">
              {item.label}
            </span>
          </button>

          {#if item.item_type === 'scoops'}
            <div class="flex items-center gap-1.5">
              <button
                type="button"
                onclick={() => changeScoops(-1)}
                class="flex h-9 w-9 items-center justify-center rounded-xl bg-zinc-800 text-zinc-200 active:scale-90"
              >
                <Minus class="h-4 w-4" />
              </button>
              <span class="min-w-[52px] text-center text-xs font-bold text-emerald-300">
                {dayLog.gainer_scoops} สกู๊ป
              </span>
              <button
                type="button"
                onclick={() => changeScoops(1)}
                class="flex h-9 w-9 items-center justify-center rounded-xl bg-zinc-800 text-zinc-200 active:scale-90"
              >
                <Plus class="h-4 w-4" />
              </button>
            </div>
          {:else if editingChecklist}
            <button
              type="button"
              onclick={() => removeChecklistItem(item.id)}
              class="rounded-lg p-1.5 text-rose-400 hover:bg-rose-500/10"
              title="ลบรายการ"
            >
              <Trash2 class="h-4 w-4" />
            </button>
          {/if}
        </div>
      {/each}
    </div>

    {#if editingChecklist}
      <div class="mt-3 flex gap-2 border-t border-zinc-800 pt-3">
        <input
          type="text"
          bind:value={newItemLabel}
          placeholder="เพิ่มรายการเช็กลิสต์ใหม่..."
          class="flex-1 rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-white placeholder:text-zinc-500"
        />
        <button
          type="button"
          onclick={addChecklistItem}
          class="rounded-xl bg-emerald-500 px-4 py-2 text-xs font-bold text-zinc-950"
        >
          เพิ่ม
        </button>
      </div>
    {/if}

    <!-- Protein Snacks Quick Chips -->
    <div class="mt-4 border-t border-zinc-800 pt-3">
      <label for="snacks-input" class="block text-xs font-medium text-zinc-400">
        โปรตีนเสริมระหว่างมื้อ (ไข่ต้ม, นมถั่วเหลือง, กล้วยหอม)
      </label>
      <div class="mt-2 flex flex-wrap gap-1.5">
        {#each ['ไข่ต้ม 2 ฟอง', 'นมถั่วเหลือง', 'กล้วยหอม 1 ลูก', 'อกไก่เซเว่น'] as snack}
          <button
            type="button"
            onclick={() => {
              snacksDraft = snacksDraft ? `${snacksDraft}, ${snack}` : snack;
              saveSnacks();
            }}
            class="rounded-lg bg-zinc-800 px-2.5 py-1 text-xs text-zinc-300 active:scale-95"
          >
            + {snack}
          </button>
        {/each}
      </div>
      <div class="mt-2 flex gap-2">
        <input
          id="snacks-input"
          type="text"
          bind:value={snacksDraft}
          onblur={saveSnacks}
          placeholder="จดของเสริมวันนี้..."
          class="flex-1 rounded-xl border border-zinc-800 bg-zinc-950 px-3 py-2 text-sm text-white placeholder:text-zinc-500"
        />
        <button
          type="button"
          onclick={saveSnacks}
          class="rounded-xl bg-zinc-800 px-3 py-2 text-xs font-semibold text-emerald-400"
        >
          บันทึก
        </button>
      </div>
    </div>
  </section>

  <!-- Body Weight Log Card -->
  <section class="rounded-2xl border border-zinc-800 bg-zinc-900 p-4">
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-2">
        <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-cyan-500/15 text-cyan-400">
          <Scale class="h-5 w-5" />
        </div>
        <div>
          <h2 class="text-base font-bold text-white">บันทึกน้ำหนักตัว</h2>
          <p class="text-xs text-zinc-400">
            เป้าหมาย {$appState.settings.start_weight} → {$appState.settings.target_weight_min}-{$appState.settings.target_weight_max} กก.
          </p>
        </div>
      </div>
      <div class="text-right">
        <div class="text-[11px] text-zinc-400">ล่าสุด</div>
        <div class="text-lg font-black text-cyan-300">{latestWeight.toFixed(1)} กก.</div>
      </div>
    </div>

    <div class="mt-4 flex items-center justify-between gap-3">
      <div class="flex items-center gap-2">
        <button
          type="button"
          onclick={() => (weightInput = Math.max(30, Number((weightInput - 0.1).toFixed(1))))}
          class="flex h-12 w-12 items-center justify-center rounded-xl bg-zinc-800 text-zinc-200 active:scale-90"
        >
          <Minus class="h-5 w-5" />
        </button>
        <input
          type="number"
          step="0.1"
          bind:value={weightInput}
          class="h-12 w-24 rounded-xl border border-zinc-700 bg-zinc-950 text-center text-xl font-black text-white"
        />
        <button
          type="button"
          onclick={() => (weightInput = Math.min(200, Number((weightInput + 0.1).toFixed(1))))}
          class="flex h-12 w-12 items-center justify-center rounded-xl bg-zinc-800 text-zinc-200 active:scale-90"
        >
          <Plus class="h-5 w-5" />
        </button>
      </div>

      <button
        type="button"
        onclick={submitWeight}
        class="h-12 flex-1 rounded-xl bg-cyan-400 px-4 text-sm font-bold text-zinc-950 active:scale-95"
      >
        บันทึกน้ำหนัก
      </button>
    </div>

    <input
      type="text"
      bind:value={weightNote}
      placeholder="โน้ตสั้นๆ (เช่น ชั่งเช้าหลังตื่นนอน)"
      class="mt-2.5 w-full rounded-xl border border-zinc-800 bg-zinc-950 px-3 py-2 text-xs text-zinc-200 placeholder:text-zinc-500"
    />

    {#if weightSavedMsg}
      <p class="mt-2 text-xs font-semibold text-emerald-400">{weightSavedMsg}</p>
    {/if}
  </section>
</div>
