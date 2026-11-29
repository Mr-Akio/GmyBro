<script lang="ts">
  import { ArrowDown, ArrowUp, Plus, Save, Sliders, Trash2 } from 'lucide-svelte';
  import { getActiveSplits, getSplitMeta } from '../lib/date';
  import { appState, deleteExercise, updateExercise, updateSettings } from '../lib/store';
  import type { Exercise, SplitKey } from '../lib/types';

  const programSplits = $derived(getActiveSplits($appState.settings.program_splits));
  let selectedSplit = $state<SplitKey>(
    getActiveSplits($appState.settings.program_splits)[0]?.key ?? 'upper_a'
  );

  $effect(() => {
    if (!programSplits.some((s) => s.key === selectedSplit) && programSplits[0]) {
      selectedSplit = programSplits[0].key;
    }
  });

  // Settings form
  let startWeight = $state($appState.settings.start_weight);
  let targetMin = $state($appState.settings.target_weight_min);
  let targetMax = $state($appState.settings.target_weight_max);
  let restSec = $state($appState.settings.default_rest_seconds);
  let heightCm = $state($appState.settings.height_cm ?? 170);
  let age = $state($appState.settings.age ?? 22);
  let sex = $state<'male' | 'female'>($appState.settings.sex ?? 'male');
  let activityMultiplier = $state($appState.settings.activity_multiplier ?? 1.5);
  let bulkSurplusKcal = $state($appState.settings.bulk_surplus_kcal ?? 350);
  let proteinPerKg = $state($appState.settings.protein_per_kg ?? 1.8);
  let savedToast = $state('');

  function saveAppSettings() {
    updateSettings({
      start_weight: Number(startWeight),
      target_weight_min: Number(targetMin),
      target_weight_max: Number(targetMax),
      default_rest_seconds: Math.max(15, Number(restSec)),
      height_cm: Number(heightCm),
      age: Number(age),
      sex,
      activity_multiplier: Number(activityMultiplier),
      bulk_surplus_kcal: Number(bulkSurplusKcal),
      protein_per_kg: Number(proteinPerKg),
      program_splits: programSplits,
      game_state: $appState.settings.game_state
    });
    savedToast = 'บันทึกการตั้งค่าแล้ว';
    setTimeout(() => (savedToast = ''), 2000);
  }

  // Exercise Edit Modal / Inline
  let editingId = $state<string | null>(null);
  let draftEx = $state<Exercise | null>(null);
  let tiersText = $state('');

  function startEdit(ex: Exercise) {
    editingId = ex.id;
    draftEx = structuredClone(ex);
    tiersText = ex.tiers.join('\n');
  }

  function startNewExercise() {
    const id = `custom_${Date.now()}`;
    const nextOrder =
      $appState.exercises.filter((e) => e.split_key === selectedSplit).length + 1;
    editingId = id;
    draftEx = {
      id,
      split_key: selectedSplit,
      sort_order: nextOrder,
      name_en: '',
      name_th: '',
      muscle_group: '',
      metric_type: 'reps',
      per_side: false,
      target_sets: 3,
      target_min: 8,
      target_max: 12,
      tiers: ['Tier 1 (ง่าย)', 'Tier 2 (ปกติ)', 'Tier 3 (ยาก)'],
      current_tier_index: 1,
      notes: ''
    };
    tiersText = draftEx.tiers.join('\n');
  }

  function saveDraftExercise() {
    if (!draftEx || !draftEx.name_en.trim()) return;
    const tiers = tiersText
      .split('\n')
      .map((s) => s.trim())
      .filter(Boolean);
    const safeTiers = tiers.length > 0 ? tiers : [draftEx.name_en.trim()];
    const tierIdx = Math.min(draftEx.current_tier_index, safeTiers.length - 1);

    updateExercise({
      ...draftEx,
      tiers: safeTiers,
      current_tier_index: Math.max(0, tierIdx)
    });
    editingId = null;
    draftEx = null;
  }

  function changeTier(ex: Exercise, delta: number) {
    const next = Math.max(0, Math.min(ex.tiers.length - 1, ex.current_tier_index + delta));
    updateExercise({ ...ex, current_tier_index: next });
  }

  const exercises = $derived(
    $appState.exercises
      .filter((e) => e.split_key === selectedSplit)
      .sort((a, b) => a.sort_order - b.sort_order)
  );
</script>

<div class="space-y-4 pb-28">
  <!-- Weight & Rest Settings -->
  <section class="rounded-2xl border border-zinc-800 bg-zinc-900 p-4">
    <div class="flex items-center gap-2">
      <Sliders class="h-4 w-4 text-emerald-400" />
      <h1 class="text-base font-bold text-white">เป้าหมายน้ำหนัก & เวลาพัก</h1>
    </div>

    <div class="mt-3 grid grid-cols-2 gap-2.5 text-xs">
      <label class="space-y-1">
        <span class="text-zinc-400">น้ำหนักเริ่มต้น (กก.)</span>
        <input
          type="number"
          step="0.5"
          bind:value={startWeight}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">เวลาพักเริ่มต้น (วินาที)</span>
        <input
          type="number"
          step="15"
          bind:value={restSec}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">เป้าน้ำหนักขั้นต่ำ (กก.)</span>
        <input
          type="number"
          step="0.5"
          bind:value={targetMin}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">เป้าน้ำหนักสูงสุด (กก.)</span>
        <input
          type="number"
          step="0.5"
          bind:value={targetMax}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">ส่วนสูง (ซม.)</span>
        <input
          type="number"
          bind:value={heightCm}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">อายุ (ปี)</span>
        <input
          type="number"
          bind:value={age}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">เพศ (สูตร BMR)</span>
        <select
          bind:value={sex}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        >
          <option value="male">ชาย</option>
          <option value="female">หญิง</option>
        </select>
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">ระดับกิจกรรม</span>
        <select
          bind:value={activityMultiplier}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        >
          <option value={1.35}>เบา (1.35x)</option>
          <option value={1.5}>เล่น 4 วัน/สัปดาห์ (1.5x)</option>
          <option value={1.65}>ค่อนข้างหนัก (1.65x)</option>
        </select>
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">บวก Bulk (kcal/วัน)</span>
        <input
          type="number"
          step="50"
          bind:value={bulkSurplusKcal}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
      <label class="space-y-1">
        <span class="text-zinc-400">โปรตีน (กรัม/กก.)</span>
        <input
          type="number"
          step="0.1"
          bind:value={proteinPerKg}
          class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm font-bold text-white"
        />
      </label>
    </div>

    <div class="mt-3 flex items-center justify-between">
      <span class="text-xs font-medium text-emerald-400">{savedToast}</span>
      <button
        type="button"
        onclick={saveAppSettings}
        class="flex items-center gap-1.5 rounded-xl bg-emerald-500 px-4 py-2 text-xs font-bold text-zinc-950 active:scale-95"
      >
        <Save class="h-4 w-4" />
        บันทึกเป้าหมาย
      </button>
    </div>
  </section>

  <!-- Split & Tier Editor -->
  <section class="rounded-2xl border border-zinc-800 bg-zinc-900 p-4">
    <div class="flex items-center justify-between">
      <h2 class="text-base font-bold text-white">ตารางฝึก & ระดับ Tier</h2>
      <button
        type="button"
        onclick={startNewExercise}
        class="flex items-center gap-1 rounded-xl bg-zinc-800 px-3 py-1.5 text-xs font-semibold text-emerald-400 active:scale-95"
      >
        <Plus class="h-4 w-4" />
        เพิ่มท่าใหม่
      </button>
    </div>

    <div class="mt-3 flex gap-1.5 overflow-x-auto pb-1">
      {#each programSplits as sp (sp.key)}
        <button
          type="button"
          onclick={() => (selectedSplit = sp.key)}
          class="shrink-0 rounded-xl px-3 py-1.5 text-xs font-semibold {selectedSplit === sp.key
            ? 'bg-emerald-500 text-zinc-950'
            : 'bg-zinc-800 text-zinc-400'}"
        >
          {sp.title} ({sp.badge})
        </button>
      {/each}
    </div>

    <div class="mt-3 space-y-2.5">
      {#each exercises as ex (ex.id)}
        <div class="rounded-xl border border-zinc-800 bg-zinc-950/60 p-3">
          {#if editingId === ex.id && draftEx}
            <div class="space-y-2.5 text-xs">
              <div class="grid grid-cols-2 gap-2">
                <input
                  type="text"
                  bind:value={draftEx.name_en}
                  placeholder="ชื่อภาษาอังกฤษ"
                  class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
                />
                <input
                  type="text"
                  bind:value={draftEx.name_th}
                  placeholder="ชื่อภาษาไทย"
                  class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
                />
              </div>
              <div class="grid grid-cols-4 gap-2">
                <label class="space-y-1">
                  <span class="text-[10px] text-zinc-400">เซต</span>
                  <input
                    type="number"
                    bind:value={draftEx.target_sets}
                    class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-white"
                  />
                </label>
                <label class="space-y-1">
                  <span class="text-[10px] text-zinc-400">ขั้นต่ำ</span>
                  <input
                    type="number"
                    bind:value={draftEx.target_min}
                    class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-white"
                  />
                </label>
                <label class="space-y-1">
                  <span class="text-[10px] text-zinc-400">เป้าสูงสุด</span>
                  <input
                    type="number"
                    bind:value={draftEx.target_max}
                    class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-2 py-1.5 text-white"
                  />
                </label>
                <label class="space-y-1">
                  <span class="text-[10px] text-zinc-400">หน่วย</span>
                  <select
                    bind:value={draftEx.metric_type}
                    class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-1.5 py-1.5 text-white"
                  >
                    <option value="reps">ครั้ง</option>
                    <option value="hold_seconds">วินาที</option>
                  </select>
                </label>
              </div>
              <label class="block space-y-1">
                <span class="text-[10px] text-zinc-400">ระดับ Tier (บรรทัดละ 1 ระดับ จากง่ายไปยาก)</span>
                <textarea
                  rows="3"
                  bind:value={tiersText}
                  class="w-full rounded-lg border border-zinc-700 bg-zinc-900 p-2 text-white"
                ></textarea>
              </label>
              <input
                type="text"
                bind:value={draftEx.notes}
                placeholder="โน้ตฟอร์มการเล่น..."
                class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
              />
              <input
                type="url"
                bind:value={draftEx.video_url}
                placeholder="ลิงก์คลิป YouTube (ถ้ามี เช่น https://youtu.be/...)"
                class="w-full rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
              />
              <div class="flex justify-end gap-2">
                <button
                  type="button"
                  onclick={() => {
                    editingId = null;
                    draftEx = null;
                  }}
                  class="rounded-lg bg-zinc-800 px-3 py-1.5 text-zinc-300"
                >
                  ยกเลิก
                </button>
                <button
                  type="button"
                  onclick={saveDraftExercise}
                  class="rounded-lg bg-emerald-500 px-3 py-1.5 font-bold text-zinc-950"
                >
                  บันทึกท่า
                </button>
              </div>
            </div>
          {:else}
            <div class="flex items-start justify-between gap-2">
              <div>
                <h3 class="text-sm font-bold text-white">
                  {ex.name_en} <span class="font-normal text-zinc-400">({ex.name_th})</span>
                </h3>
                <p class="mt-0.5 text-xs text-emerald-400">
                  Tier {ex.current_tier_index + 1}/{ex.tiers.length}: {ex.tiers[ex.current_tier_index]}
                </p>
                <p class="mt-0.5 text-[11px] text-zinc-400">
                  {ex.target_sets} เซต × {ex.target_min === ex.target_max
                    ? ex.target_max
                    : `${ex.target_min}-${ex.target_max}`}
                  {ex.metric_type === 'hold_seconds' ? 'วิ' : 'ครั้ง'}
                </p>
              </div>

              <div class="flex items-center gap-1">
                <button
                  type="button"
                  onclick={() => changeTier(ex, -1)}
                  disabled={ex.current_tier_index === 0}
                  class="rounded-lg bg-zinc-800 p-1.5 text-zinc-300 disabled:opacity-30"
                  title="ลด Tier"
                >
                  <ArrowDown class="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onclick={() => changeTier(ex, 1)}
                  disabled={ex.current_tier_index >= ex.tiers.length - 1}
                  class="rounded-lg bg-zinc-800 p-1.5 text-emerald-400 disabled:opacity-30"
                  title="อัปเกรด Tier"
                >
                  <ArrowUp class="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onclick={() => startEdit(ex)}
                  class="rounded-lg bg-zinc-800 px-2.5 py-1.5 text-xs text-zinc-200"
                >
                  แก้
                </button>
                <button
                  type="button"
                  onclick={() => deleteExercise(ex.id)}
                  class="rounded-lg bg-zinc-800 p-1.5 text-rose-400"
                  title="ลบท่า"
                >
                  <Trash2 class="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          {/if}
        </div>
      {/each}

      {#if editingId && draftEx && !exercises.some((e) => e.id === editingId)}
        <div class="rounded-xl border border-emerald-500/40 bg-zinc-950 p-3 space-y-2.5 text-xs">
          <div class="font-bold text-emerald-400">
            เพิ่มท่าใหม่ลง {getSplitMeta(selectedSplit, programSplits).title}
          </div>
          <div class="grid grid-cols-2 gap-2">
            <input
              type="text"
              bind:value={draftEx.name_en}
              placeholder="ชื่อภาษาอังกฤษ"
              class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
            />
            <input
              type="text"
              bind:value={draftEx.name_th}
              placeholder="ชื่อภาษาไทย"
              class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
            />
          </div>
          <div class="grid grid-cols-2 gap-2">
            <input
              type="text"
              bind:value={draftEx.muscle_group}
              placeholder="กลุ่มกล้ามเนื้อ"
              class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
            />
            <select
              bind:value={draftEx.metric_type}
              class="rounded-lg border border-zinc-700 bg-zinc-900 px-2.5 py-2 text-white"
            >
              <option value="reps">นับเป็นครั้ง (Reps)</option>
              <option value="hold_seconds">จับเวลาค้าง (วินาที)</option>
            </select>
          </div>
          <div class="flex justify-end gap-2">
            <button
              type="button"
              onclick={() => {
                editingId = null;
                draftEx = null;
              }}
              class="rounded-lg bg-zinc-800 px-3 py-1.5 text-zinc-300"
            >
              ยกเลิก
            </button>
            <button
              type="button"
              onclick={saveDraftExercise}
              class="rounded-lg bg-emerald-500 px-3 py-1.5 font-bold text-zinc-950"
            >
              บันทึกท่าใหม่
            </button>
          </div>
        </div>
      {/if}
    </div>
  </section>
</div>
