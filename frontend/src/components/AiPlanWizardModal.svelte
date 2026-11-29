<script lang="ts">
  import { BookOpen, Check, ExternalLink, Loader2, ShieldCheck, Sparkles, X } from 'lucide-svelte';
  import {
    recommendPlanWithAi,
    type RecommendPlanRequest,
    type RecommendPlanResponse
  } from '../lib/api';
  import { vibrate } from '../lib/audio';
  import { appState, applyAiPlan, applyAiProteinChecklist } from '../lib/store';

  interface Props {
    open: boolean;
    onclose: () => void;
    onapplied?: (firstSplitKey?: string) => void;
  }

  let { open, onclose, onapplied }: Props = $props();

  const latestWeight = $derived(
    $appState.weight_logs[$appState.weight_logs.length - 1]?.weight_kg ??
      $appState.settings.start_weight
  );

  // Interactive Questionnaire State (0 = Let AI decide optimal schedule)
  let weightKg = $state(45);
  let heightCm = $state(170);
  let age = $state(22);
  let sex = $state<'male' | 'female'>('male');
  let goal = $state<RecommendPlanRequest['goal']>('bulk_muscle');
  let location = $state<RecommendPlanRequest['location']>('home_bodyweight');
  let daysPerWeek = $state(0);
  let minutesPerSession = $state(0);
  let focusArea = $state('สมส่วนทั้งตัว');
  let proteinSources = $state<string[]>([
    'ข้าว+อกไก่/หมู',
    'ไข่ต้ม / ไข่ไก่',
    'เกนเนอร์ (BAAM MASS)',
    'นม / นมถั่วเหลือง'
  ]);
  let extraNote = $state('');

  const PROTEIN_OPTIONS = [
    'ข้าว+อกไก่/หมู',
    'ไข่ต้ม / ไข่ไก่',
    'เกนเนอร์ (BAAM MASS)',
    'เวย์โปรตีน (Whey)',
    'นม / นมถั่วเหลือง',
    'ปลา / ทูน่า',
    'เต้าหู้ / ถั่ว (พืช)'
  ];

  function toggleProteinSource(source: string) {
    if (proteinSources.includes(source)) {
      proteinSources = proteinSources.filter((s) => s !== source);
    } else {
      proteinSources = [...proteinSources, source];
    }
  }

  let loading = $state(false);
  let errorMsg = $state('');
  let result = $state<RecommendPlanResponse | null>(null);
  let syncProteinChecklist = $state(true);
  let checklistAppliedNotice = $state('');

  $effect(() => {
    if (open) {
      weightKg = latestWeight;
      heightCm = $appState.settings.height_cm ?? 170;
      age = $appState.settings.age ?? 22;
      sex = $appState.settings.sex ?? 'male';
      errorMsg = '';
    }
  });

  async function handleGeneratePlan() {
    if (loading) return;
    loading = true;
    errorMsg = '';
    result = null;
    try {
      const plan = await recommendPlanWithAi($appState, {
        weight_kg: Number(weightKg),
        height_cm: Number(heightCm),
        age: Number(age),
        sex,
        goal,
        location,
        days_per_week: daysPerWeek,
        minutes_per_session: minutesPerSession,
        focus_area: focusArea,
        protein_sources: proteinSources,
        extra_note: extraNote.trim()
      });
      result = plan;
      vibrate(35);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : 'ไม่สามารถสร้างตารางได้';
    } finally {
      loading = false;
    }
  }

  function handleApplyChecklistOnly() {
    if (!result?.nutrition_plan.protein_list?.length) return;
    applyAiProteinChecklist(result.nutrition_plan.protein_list);
    vibrate(30);
    checklistAppliedNotice = 'อัปเดตเช็กลิสต์สาย Bulk แล้ว!';
    setTimeout(() => (checklistAppliedNotice = ''), 2500);
  }

  function handleApplyPlan() {
    if (!result) return;
    const proteinList = syncProteinChecklist ? result.nutrition_plan.protein_list : undefined;
    applyAiPlan(result.settings_patch, result.splits ?? [], result.exercises ?? [], proteinList);
    vibrate([40, 60, 40]);
    onapplied?.(result.splits?.[0]?.key);
    onclose();
  }

  const groupedPreview = $derived.by(() => {
    if (!result) return [];
    const splits =
      result.splits && result.splits.length > 0
        ? result.splits
        : Array.from(new Set(result.exercises.map((e) => e.split_key))).map((k) => ({
            key: k,
            title: k,
            badge: 'ฝึก'
          }));

    return splits
      .map((s) => ({
        key: s.key,
        title: s.title,
        badge: s.badge,
        items: result!.exercises.filter((e) => e.split_key === s.key)
      }))
      .filter((g) => g.items.length > 0);
  });
</script>

{#if open}
  <div
    role="dialog"
    aria-modal="true"
    aria-label="AI Coach ออกแบบโปรแกรม"
    class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-2 backdrop-blur-sm sm:items-center"
  >
    <div class="gb-card flex max-h-[90dvh] w-full max-w-md flex-col shadow-2xl">
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-white/[0.08] p-4">
        <div class="flex items-center gap-2.5">
          <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-emerald-500/20 text-emerald-400">
            <Sparkles class="h-4 w-4" aria-hidden="true" />
          </div>
          <div>
            <h2 class="text-sm font-bold text-white">AI Coach ออกแบบโปรแกรมให้คุณ</h2>
            <p class="text-[11px] text-zinc-400">Gemini 3.8 Flash · คิดโปรแกรมอิสระ + อ้างอิงงานวิจัยจริง</p>
          </div>
        </div>
        <button
          type="button"
          onclick={onclose}
          aria-label="ปิดหน้าต่าง AI จัดตาราง"
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-300 hover:text-white"
        >
          <X class="h-5 w-5" aria-hidden="true" />
        </button>
      </div>

      <!-- Scrollable Body -->
      <div class="flex-1 space-y-4 overflow-y-auto p-4 text-xs">
        {#if !result}
          <!-- Body Stats -->
          <div class="grid grid-cols-4 gap-2">
            <label class="space-y-1">
              <span class="text-[11px] text-zinc-400">นน. (กก.)</span>
              <input
                type="number"
                step="0.5"
                bind:value={weightKg}
                class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-2.5 py-2 text-sm font-bold text-white"
              />
            </label>
            <label class="space-y-1">
              <span class="text-[11px] text-zinc-400">สูง (ซม.)</span>
              <input
                type="number"
                bind:value={heightCm}
                class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-2.5 py-2 text-sm font-bold text-white"
              />
            </label>
            <label class="space-y-1">
              <span class="text-[11px] text-zinc-400">อายุ</span>
              <input
                type="number"
                bind:value={age}
                class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-2.5 py-2 text-sm font-bold text-white"
              />
            </label>
            <label class="space-y-1">
              <span class="text-[11px] text-zinc-400">เพศ</span>
              <select
                bind:value={sex}
                class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-2 py-2 text-sm font-bold text-white"
              >
                <option value="male">ชาย</option>
                <option value="female">หญิง</option>
              </select>
            </label>
          </div>

          <!-- Goal -->
          <div>
            <div class="mb-1.5 font-semibold text-zinc-300">1. เป้าหมายหลักของคุณ</div>
            <div class="grid grid-cols-3 gap-1.5">
              {#each [
                { id: 'bulk_muscle', label: 'เพิ่มน้ำหนัก + เพิ่มกล้าม' },
                { id: 'weight_gain', label: 'เน้นเพิ่มน้ำหนักตัว' },
                { id: 'recomp', label: 'ฟิตกระชับ + เพิ่มแรง' }
              ] as opt (opt.id)}
                <button
                  type="button"
                  onclick={() => (goal = opt.id as RecommendPlanRequest['goal'])}
                  class="rounded-xl border px-2 py-2.5 text-center font-semibold transition {goal === opt.id
                    ? 'border-emerald-400 bg-emerald-500/20 text-emerald-200'
                    : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                >
                  {opt.label}
                </button>
              {/each}
            </div>
          </div>

          <!-- Location -->
          <div>
            <div class="mb-1.5 font-semibold text-zinc-300">2. สถานที่ & อุปกรณ์ที่มี</div>
            <div class="grid grid-cols-3 gap-1.5">
              {#each [
                { id: 'home_bodyweight', label: 'ที่บ้าน (ตัวเปล่า/เป้)' },
                { id: 'home_dumbbells', label: 'ที่บ้าน + ดัมเบล/บาร์' },
                { id: 'gym', label: 'เล่นที่ยิม (อุปกรณ์ครบ)' }
              ] as opt (opt.id)}
                <button
                  type="button"
                  onclick={() => (location = opt.id as RecommendPlanRequest['location'])}
                  class="rounded-xl border px-2 py-2.5 text-center font-semibold transition {location === opt.id
                    ? 'border-cyan-400 bg-cyan-500/20 text-cyan-200'
                    : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                >
                  {opt.label}
                </button>
              {/each}
            </div>
          </div>

          <!-- Frequency & Duration -->
          <div class="grid grid-cols-2 gap-3">
            <div>
              <div class="mb-1.5 font-semibold text-zinc-300">3. วัน/สัปดาห์</div>
              <div class="grid grid-cols-4 gap-1">
                {#each [
                  { v: 0, l: 'AI คิดให้' },
                  { v: 3, l: '3' },
                  { v: 4, l: '4' },
                  { v: 5, l: '5' }
                ] as opt (opt.v)}
                  <button
                    type="button"
                    onclick={() => (daysPerWeek = opt.v)}
                    class="rounded-xl border py-2 text-[11px] font-bold {daysPerWeek === opt.v
                      ? 'border-emerald-400 bg-emerald-500/20 text-emerald-200'
                      : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                  >
                    {opt.l}
                  </button>
                {/each}
              </div>
            </div>
            <div>
              <div class="mb-1.5 font-semibold text-zinc-300">4. เวลาต่อครั้ง</div>
              <div class="grid grid-cols-4 gap-1">
                {#each [
                  { v: 0, l: 'AI คิดให้' },
                  { v: 25, l: '25น.' },
                  { v: 45, l: '45น.' },
                  { v: 60, l: '60น.' }
                ] as opt (opt.v)}
                  <button
                    type="button"
                    onclick={() => (minutesPerSession = opt.v)}
                    class="rounded-xl border py-2 text-[11px] font-bold {minutesPerSession === opt.v
                      ? 'border-emerald-400 bg-emerald-500/20 text-emerald-200'
                      : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                  >
                    {opt.l}
                  </button>
                {/each}
              </div>
            </div>
          </div>

          <!-- Focus Area -->
          <div>
            <div class="mb-1.5 font-semibold text-zinc-300">5. จุดที่อยากเน้นเป็นพิเศษ</div>
            <div class="flex flex-wrap gap-1.5">
              {#each ['สมส่วนทั้งตัว', 'อก & ไหล่', 'แขนใหญ่ขึ้น', 'หลังกว้าง', 'ขา & ก้น'] as area}
                <button
                  type="button"
                  onclick={() => (focusArea = area)}
                  class="rounded-xl border px-3 py-1.5 font-semibold {focusArea === area
                    ? 'border-amber-400 bg-amber-500/20 text-amber-200'
                    : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                >
                  {area}
                </button>
              {/each}
            </div>
          </div>

          <!-- Protein Sources (Multi-select) -->
          <div>
            <div class="mb-1.5 font-semibold text-zinc-300">
              6. แหล่งโปรตีน / อาหารเสริมที่กิน (เลือกได้หลายข้อ)
            </div>
            <div class="flex flex-wrap gap-1.5">
              {#each PROTEIN_OPTIONS as srcOpt}
                {@const active = proteinSources.includes(srcOpt)}
                <button
                  type="button"
                  onclick={() => toggleProteinSource(srcOpt)}
                  class="rounded-xl border px-3 py-1.5 font-semibold transition {active
                    ? 'border-cyan-400 bg-cyan-500/20 text-cyan-200'
                    : 'border-zinc-800 bg-zinc-950 text-zinc-400'}"
                >
                  {active ? '✓ ' : ''}{srcOpt}
                </button>
              {/each}
            </div>
          </div>

          <!-- Optional note -->
          <input
            type="text"
            bind:value={extraNote}
            placeholder="โน้ตเพิ่มเติม (ถ้ามี) เช่น มีเกนเนอร์ BAAM, ปวดข้อมือซ้าย..."
            class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2.5 text-xs text-white placeholder:text-zinc-500"
          />

          {#if errorMsg}
            <p class="rounded-xl bg-rose-500/15 px-3 py-2 text-rose-300">{errorMsg}</p>
          {/if}
        {:else}
          <!-- Distilled Research-Grounded Result -->
          <div class="space-y-3">
            <div class="rounded-xl border border-emerald-500/40 bg-emerald-500/10 p-3">
              <div class="flex items-center justify-between text-[11px] font-semibold text-emerald-300">
                <span class="flex items-center gap-1">
                  <ShieldCheck class="h-3.5 w-3.5" />
                  {result.program_name || 'โปรแกรมแนะนำ'} ({result.model_used})
                </span>
                {#if result.grounded_with_search}
                  <span class="rounded bg-emerald-500/20 px-1.5 py-0.5 text-[10px]">
                    Search Grounded
                  </span>
                {/if}
              </div>
              <p class="mt-1.5 text-xs leading-relaxed text-zinc-100">{result.coach_summary}</p>
            </div>

            <!-- Nutrition Target Card -->
            <div class="rounded-xl border border-zinc-800 bg-zinc-950 p-3">
              <div class="font-bold text-cyan-300">เป้าหมายสารอาหารที่แนะนำ</div>
              <div class="mt-2 grid grid-cols-4 gap-1.5 text-center">
                <div class="rounded-lg bg-zinc-900 p-2">
                  <div class="text-[10px] text-zinc-400">แคลอรี่</div>
                  <div class="font-black text-white">{result.nutrition_plan.daily_kcal}</div>
                </div>
                <div class="rounded-lg bg-zinc-900 p-2">
                  <div class="text-[10px] text-zinc-400">โปรตีน</div>
                  <div class="font-black text-cyan-300">{result.nutrition_plan.protein_g}g</div>
                </div>
                <div class="rounded-lg bg-zinc-900 p-2">
                  <div class="text-[10px] text-zinc-400">คาร์บ</div>
                  <div class="font-black text-zinc-200">{result.nutrition_plan.carbs_g}g</div>
                </div>
                <div class="rounded-lg bg-zinc-900 p-2">
                  <div class="text-[10px] text-zinc-400">ไขมัน</div>
                  <div class="font-black text-zinc-200">{result.nutrition_plan.fat_g}g</div>
                </div>
              </div>
              <p class="mt-2 text-[11px] text-zinc-300">{result.nutrition_plan.meal_advice}</p>
              {#if result.nutrition_plan.protein_list && result.nutrition_plan.protein_list.length > 0}
                <ul class="mt-2 space-y-1 border-t border-zinc-800 pt-2 text-[11px] text-cyan-200">
                  {#each result.nutrition_plan.protein_list as pItem}
                    <li>• {pItem}</li>
                  {/each}
                </ul>
                <div class="mt-2.5 flex items-center justify-between gap-2 rounded-lg bg-zinc-900 px-2.5 py-2">
                  <label class="flex cursor-pointer items-center gap-2 text-[11px] font-medium text-emerald-300">
                    <input
                      type="checkbox"
                      bind:checked={syncProteinChecklist}
                      class="h-4 w-4 rounded accent-emerald-500"
                    />
                    <span>สร้างเป็นเช็กลิสต์ใน "สาย Bulk" อัตโนมัติ</span>
                  </label>
                  <button
                    type="button"
                    onclick={handleApplyChecklistOnly}
                    class="shrink-0 rounded-md bg-zinc-800 px-2 py-1 text-[10px] font-semibold text-cyan-300 hover:bg-zinc-700"
                  >
                    {checklistAppliedNotice ? checklistAppliedNotice : 'อัปเดตเฉพาะเช็กลิสต์'}
                  </button>
                </div>
              {/if}
            </div>

            <!-- Filtered Science Takeaways -->
            {#if result.science_takeaways?.length > 0}
              <div class="rounded-xl border border-zinc-800 bg-zinc-950/70 p-3">
                <div class="font-bold text-amber-300">เหตุผลเชิงวิทยาศาสตร์ที่กรองมาแล้ว</div>
                <ul class="mt-1.5 space-y-1 text-[11px] text-zinc-300">
                  {#each result.science_takeaways as point}
                    <li>• {point}</li>
                  {/each}
                </ul>
              </div>
            {/if}

            <!-- Real Research Citations -->
            {#if result.references?.length > 0}
              <div class="rounded-xl border border-zinc-800 bg-zinc-950/70 p-3">
                <div class="flex items-center gap-1.5 font-bold text-emerald-300">
                  <BookOpen class="h-3.5 w-3.5" />
                  งานวิจัยและแหล่งอ้างอิงจริง
                </div>
                <div class="mt-2 space-y-2">
                  {#each result.references as refItem, rIdx (`${refItem.citation}_${rIdx}`)}
                    <div class="rounded-lg bg-zinc-900/90 p-2 text-[11px]">
                      <div class="flex items-start justify-between gap-2 font-semibold text-zinc-100">
                        <span>{refItem.citation}</span>
                        {#if refItem.url}
                          <a
                            href={refItem.url}
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex shrink-0 items-center gap-0.5 text-[10px] text-cyan-400 underline"
                          >
                            ที่มา <ExternalLink class="h-3 w-3" />
                          </a>
                        {/if}
                      </div>
                      <p class="mt-0.5 text-zinc-400">{refItem.finding}</p>
                    </div>
                  {/each}
                </div>
              </div>
            {/if}

            <!-- Exercises Preview -->
            <div class="space-y-2">
              <div class="font-bold text-white">ตารางฝึกที่จะแอดให้ ({result.exercises.length} ท่า)</div>
              {#each groupedPreview as grp (grp.key)}
                <div class="rounded-xl border border-zinc-800 bg-zinc-950 p-2.5">
                  <div class="mb-1.5 flex items-center justify-between font-bold text-emerald-400">
                    <span>{grp.title}</span>
                    <span class="text-[10px] font-normal text-zinc-400">{grp.badge}</span>
                  </div>
                  <div class="space-y-1">
                    {#each grp.items as ex (ex.id)}
                      <div class="flex items-center justify-between text-[11px]">
                        <span class="text-zinc-200">
                          {ex.name_en} <span class="text-zinc-500">({ex.name_th})</span>
                        </span>
                        <span class="font-mono text-zinc-400">
                          {ex.target_sets}×{ex.target_min === ex.target_max
                            ? ex.target_max
                            : `${ex.target_min}-${ex.target_max}`}
                        </span>
                      </div>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
      </div>

      <!-- Footer Actions -->
      <div class="border-t border-zinc-800 p-3">
        {#if !result}
          <button
            type="button"
            disabled={loading}
            onclick={handleGeneratePlan}
            class="flex w-full items-center justify-center gap-2 rounded-xl bg-emerald-500 py-3 text-xs font-bold text-zinc-950 disabled:opacity-60 active:scale-95"
          >
            {#if loading}
              <Loader2 class="h-4 w-4 animate-spin" />
              กำลังค้นคว้างานวิจัย & ออกแบบโปรแกรมด้วย Gemini 3.8...
            {:else}
              <Sparkles class="h-4 w-4" />
              ให้ AI ค้นวิจัย & ออกแบบโปรแกรมเลย (Gemini 3.8)
            {/if}
          </button>
        {:else}
          <div class="flex gap-2">
            <button
              type="button"
              onclick={() => (result = null)}
              class="rounded-xl bg-zinc-800 px-4 py-3 text-xs font-semibold text-zinc-300"
            >
              ถามใหม่
            </button>
            <button
              type="button"
              onclick={handleApplyPlan}
              class="flex flex-1 items-center justify-center gap-1.5 rounded-xl bg-emerald-500 py-3 text-xs font-bold text-zinc-950 active:scale-95"
            >
              <Check class="h-4 w-4 stroke-[3]" />
              แอดตาราง & เป้าหมายนี้เข้าแอปเลย
            </button>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
