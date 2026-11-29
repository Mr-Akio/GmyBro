<script lang="ts">
  import { onDestroy } from 'svelte';
  import {
    Backpack,
    Check,
    ChevronDown,
    ChevronUp,
    Clock,
    Flame,
    Minus,
    Play,
    PlayCircle,
    Plus,
    RotateCcw,
    Sparkles,
    Square,
    Timer,
    Volume2,
    VolumeX
  } from 'lucide-svelte';
  import {
    playCelebrationFanfare,
    playCheckPop,
    playTick,
    playTimerDone,
    setSoundMuted,
    vibrate,
    WakeLockController
  } from '../lib/audio';
  import { calculateBackpackKg } from '../lib/calculators';
  import {
    formatLocalDate,
    getActiveSplits,
    getSplitMeta,
    splitForDate,
    thaiWeekday
  } from '../lib/date';
  import { computeGameSummary } from '../lib/gamification';
  import { evaluateProgression } from '../lib/progression';
  import {
    activeTab,
    appState,
    bumpExerciseTargetMax,
    markDayCelebrated,
    saveWorkoutLog,
    showToast,
    triggerXpBurst,
    upgradeExerciseTier
  } from '../lib/store';
  import type { Exercise, FatigueRating, SetLogEntry, SplitKey, WorkoutLog } from '../lib/types';
  import AiPlanWizardModal from './AiPlanWizardModal.svelte';
  import BroMascot from './BroMascot.svelte';
  import CelebrationModal from './CelebrationModal.svelte';
  import ExerciseFormModal from './ExerciseFormModal.svelte';
  import QuestsModal from './QuestsModal.svelte';

  const today = formatLocalDate();
  const programSplits = $derived(getActiveSplits($appState.settings.program_splits));
  const scheduledSplit = $derived(splitForDate(today, programSplits));
  let activeSplit = $state<SplitKey>(splitForDate(today, $appState.settings.program_splits));
  const activeMeta = $derived(getSplitMeta(activeSplit, programSplits));
  let showRules = $state(false);
  let soundEnabled = $state(true);
  let aiWizardOpen = $state(false);
  let formModalExercise = $state<Exercise | null>(null);
  let celebrationOpen = $state(false);
  let questsOpen = $state(false);

  const game = $derived(computeGameSummary($appState, today));

  // Screen Wake Lock
  const wakeLock = new WakeLockController();
  let wakeLockActive = $state(false);

  async function toggleWakeLock() {
    if (wakeLockActive) {
      await wakeLock.release();
      wakeLockActive = false;
      showToast('ปิดโหมดจอกันดับแล้ว', 'info');
    } else {
      wakeLockActive = await wakeLock.acquire();
      showToast(wakeLockActive ? 'เปิดโหมดจอกันดับแล้ว' : 'อุปกรณ์ไม่รองรับจอกันดับ', wakeLockActive ? 'success' : 'warning');
    }
  }

  // Rest Timer state
  let restSecondsLeft = $state(0);
  let restTargetSeconds = $state(90);
  let restRunning = $state(false);
  let restInterval: ReturnType<typeof setInterval> | null = null;

  const restProgressPct = $derived(
    restTargetSeconds > 0 ? Math.min(100, Math.round((restSecondsLeft / restTargetSeconds) * 100)) : 0
  );

  function startRestTimer(seconds?: number) {
    const duration = seconds ?? $appState.settings.default_rest_seconds ?? 90;
    restTargetSeconds = duration;
    restSecondsLeft = duration;
    restRunning = true;
    if (restInterval) clearInterval(restInterval);
    restInterval = setInterval(() => {
      if (restSecondsLeft <= 1) {
        stopRestTimer(true);
      } else {
        restSecondsLeft -= 1;
        if (restSecondsLeft <= 3 && soundEnabled) {
          playTick(false);
        }
      }
    }, 1000);
  }

  function adjustRest(delta: number) {
    restSecondsLeft = Math.max(5, restSecondsLeft + delta);
    restTargetSeconds = Math.max(restTargetSeconds, restSecondsLeft);
  }

  function stopRestTimer(completed: boolean = false) {
    if (restInterval) {
      clearInterval(restInterval);
      restInterval = null;
    }
    restRunning = false;
    restSecondsLeft = 0;
    if (completed && soundEnabled) {
      playTimerDone();
    }
  }

  // Isometric Hold Timer (Plank / Wall Sit)
  let holdExerciseId = $state<string | null>(null);
  let holdSetIndex = $state<number>(0);
  let holdSecondsLeft = $state<number>(0);
  let holdInterval: ReturnType<typeof setInterval> | null = null;

  function startHoldTimer(ex: Exercise, setIdx: number, durationSec: number) {
    stopHoldTimer();
    holdExerciseId = ex.id;
    holdSetIndex = setIdx;
    holdSecondsLeft = durationSec;
    if (soundEnabled) playTick(true);

    holdInterval = setInterval(() => {
      if (holdSecondsLeft <= 1) {
        const targetEx = ex;
        const targetIdx = setIdx;
        stopHoldTimer();
        if (soundEnabled) playTimerDone();
        markSetDone(targetEx, targetIdx, durationSec);
      } else {
        holdSecondsLeft -= 1;
        if (holdSecondsLeft <= 3 && soundEnabled) playTick(false);
      }
    }, 1000);
  }

  function stopHoldTimer() {
    if (holdInterval) {
      clearInterval(holdInterval);
      holdInterval = null;
    }
    holdExerciseId = null;
    holdSecondsLeft = 0;
  }

  // 3-Second Tempo Pacer
  let tempoEnabled = $state(false);
  let tempoBeat = $state(0);
  let tempoInterval: ReturnType<typeof setInterval> | null = null;

  const TEMPO_PHASES = [
    { label: 'ลง 1', color: 'bg-amber-500/20 text-amber-200 border-amber-500/40', accent: false },
    { label: 'ลง 2', color: 'bg-amber-500/25 text-amber-100 border-amber-400/50', accent: false },
    { label: 'ลง 3', color: 'bg-orange-500/30 text-orange-100 border-orange-400/60', accent: false },
    { label: 'ค้าง 1', color: 'bg-cyan-500/25 text-cyan-100 border-cyan-400/60', accent: false },
    { label: 'ดัน / ดึงขึ้น!', color: 'bg-emerald-500/30 text-emerald-100 border-emerald-400/70', accent: true }
  ];

  function toggleTempoPacer() {
    if (tempoEnabled) {
      if (tempoInterval) clearInterval(tempoInterval);
      tempoInterval = null;
      tempoEnabled = false;
      tempoBeat = 0;
      return;
    }
    tempoEnabled = true;
    tempoBeat = 0;
    if (soundEnabled) playTick(false);
    tempoInterval = setInterval(() => {
      tempoBeat = (tempoBeat + 1) % TEMPO_PHASES.length;
      if (soundEnabled) {
        playTick(TEMPO_PHASES[tempoBeat].accent);
      }
    }, 1000);
  }

  onDestroy(() => {
    if (restInterval) clearInterval(restInterval);
    if (holdInterval) clearInterval(holdInterval);
    if (tempoInterval) clearInterval(tempoInterval);
    void wakeLock.release();
  });

  // Local draft sets map keyed by exercise.id
  let draftSets = $state<Record<string, SetLogEntry[]>>({});
  let draftFatigue = $state<Record<string, FatigueRating>>({});

  // Backpack Load Calculator state
  let showBackpackCalc = $state(false);
  let bottles600ml = $state(2);
  let bottles1500ml = $state(2);
  let emptyBagKg = $state(0.5);
  const backpackKg = $derived(calculateBackpackKg(bottles600ml, bottles1500ml, emptyBagKg));

  function getPreviousLog(exerciseId: string): WorkoutLog | undefined {
    return $appState.workout_logs
      .filter((l) => l.exercise_id === exerciseId && l.workout_date < today)
      .sort((a, b) => b.workout_date.localeCompare(a.workout_date))[0];
  }

  function getTodayLog(exerciseId: string): WorkoutLog | undefined {
    return $appState.workout_logs.find(
      (l) => l.exercise_id === exerciseId && l.workout_date === today
    );
  }

  function getSets(ex: Exercise): SetLogEntry[] {
    if (draftSets[ex.id]) return draftSets[ex.id];
    const existing = getTodayLog(ex.id);
    if (existing) return existing.sets_data;

    const prev = getPreviousLog(ex.id);
    return Array.from({ length: ex.target_sets }, (_, idx) => {
      const prevVal = prev?.sets_data[idx]?.value;
      return {
        set_number: idx + 1,
        value: prevVal ?? ex.target_min,
        completed: false
      };
    });
  }

  function getFatigue(ex: Exercise): FatigueRating {
    return draftFatigue[ex.id] ?? getTodayLog(ex.id)?.fatigue ?? 'good';
  }

  function updateSetValue(ex: Exercise, setIdx: number, delta: number) {
    const sets = structuredClone(getSets(ex));
    const step = ex.metric_type === 'hold_seconds' ? 5 * delta : delta;
    sets[setIdx].value = Math.max(1, sets[setIdx].value + step);
    draftSets = { ...draftSets, [ex.id]: sets };
    persistExerciseDraft(ex, sets, getFatigue(ex));
  }

  function markSetDone(ex: Exercise, setIdx: number, forcedValue?: number) {
    const sets = structuredClone(getSets(ex));
    if (forcedValue !== undefined) {
      sets[setIdx].value = forcedValue;
    }
    const nextDone = !sets[setIdx].completed;
    sets[setIdx].completed = nextDone;
    draftSets = { ...draftSets, [ex.id]: sets };

    playCheckPop(nextDone);
    if (nextDone) {
      vibrate(35);
      triggerXpBurst('+10 XP');
      startRestTimer($appState.settings.default_rest_seconds || 90);
      if (sets.every((s) => s.completed)) {
        showToast(`จบครบ ${sets.length} เซตท่า ${ex.name_en} แล้ว!`, 'success');
      }
    }
    persistExerciseDraft(ex, sets, getFatigue(ex));
  }

  let highlightedExId = $state<string | null>(null);
  function jumpToNextPendingExercise() {
    if (!nextPending) return;
    const el = document.getElementById(`ex-${nextPending.exercise.id}`);
    el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    highlightedExId = nextPending.exercise.id;
    playCheckPop(true);
    setTimeout(() => {
      if (highlightedExId === nextPending.exercise.id) highlightedExId = null;
    }, 1300);
  }

  function setFatigueRating(ex: Exercise, fatigue: FatigueRating) {
    draftFatigue = { ...draftFatigue, [ex.id]: fatigue };
    const sets = structuredClone(getSets(ex));
    persistExerciseDraft(ex, sets, fatigue);
    vibrate(25);
  }

  function persistExerciseDraft(ex: Exercise, sets: SetLogEntry[], fatigue: FatigueRating) {
    if (activeSplit === 'rest') return;
    if (!sets.some((s) => s.completed)) return;
    saveWorkoutLog({
      workout_date: today,
      split_key: activeSplit,
      exercise: ex,
      sets_data: sets,
      fatigue
    });

    const allSplitDone =
      splitExercises.length > 0 &&
      splitExercises.every((item) => {
        const s = item.id === ex.id ? sets : getSets(item);
        return s.length > 0 && s.every((row) => row.completed);
      });

    if (allSplitDone && !game.todayAlreadyCelebrated) {
      markDayCelebrated(today);
      if (soundEnabled) playCelebrationFanfare();
      celebrationOpen = true;
    }
  }

  const splitExercises = $derived(
    activeSplit === 'rest'
      ? []
      : $appState.exercises
          .filter((e) => e.split_key === activeSplit)
          .sort((a, b) => a.sort_order - b.sort_order)
  );

  const completedCount = $derived(
    splitExercises.filter((ex) => {
      const sets = getSets(ex);
      return sets.length > 0 && sets.every((s) => s.completed);
    }).length
  );

  const sessionPct = $derived(
    splitExercises.length > 0 ? Math.round((completedCount / splitExercises.length) * 100) : 0
  );

  const nextPending = $derived.by(() => {
    for (const ex of splitExercises) {
      const sets = getSets(ex);
      const nextSet = sets.find((s) => !s.completed);
      if (nextSet) {
        return { exercise: ex, setNumber: nextSet.set_number };
      }
    }
    return null;
  });

  const claimableQuests = $derived(
    game.dailyQuests.filter((q) => q.completed && !q.claimed).length
  );

  function formatMMSS(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${m}:${String(s).padStart(2, '0')}`;
  }
</script>

<div class="space-y-4 pb-28">
  <!-- Compact Mascot + Daily Quest Cheer Bar -->
  <button
    type="button"
    onclick={() => {
      playCheckPop(true);
      questsOpen = true;
    }}
    class="gb-card flex w-full items-center gap-3 px-3.5 py-3 text-left transition hover:border-white/15 active:scale-[0.99]"
  >
    <BroMascot mood={game.mascotMood} size={44} />
    <div class="min-w-0 flex-1">
      <div class="flex items-center justify-between gap-2 text-xs font-bold text-emerald-400">
        <span>Lv.{game.level} {game.rankTitle}</span>
        {#if claimableQuests > 0}
          <span class="animate-pulse rounded-md bg-amber-400 px-2 py-0.5 text-[11px] font-black text-zinc-950">
            รับรางวัลได้ ({claimableQuests})
          </span>
        {:else}
          <span class="rounded-md bg-amber-500/15 px-2 py-0.5 text-[11px] tabular-nums text-amber-300">
            ภารกิจ {game.questsCompletedCount}/3 · แตะดู
          </span>
        {/if}
      </div>
      <p class="mt-0.5 truncate text-xs text-zinc-200">{game.mascotMessage}</p>
    </div>
  </button>

  <!-- Workout Header & Controls Card -->
  <section class="gb-card p-4">
    <div class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-2 text-xs font-semibold text-emerald-400">
          <span>วัน{thaiWeekday(today)} ({today})</span>
          {#if activeSplit !== scheduledSplit}
            <span class="rounded-full bg-amber-500/15 px-2 py-0.5 text-[11px] text-amber-300">
              สลับตารางชดเชย
            </span>
          {/if}
        </div>
        <h1 class="mt-1 text-2xl font-black tracking-tight text-white">
          {activeMeta.title}
        </h1>
        <p class="text-xs text-zinc-400">
          {activeMeta.subtitle} · {activeMeta.duration}
        </p>
      </div>

      <button
        type="button"
        onclick={() => (aiWizardOpen = true)}
        class="flex min-h-[42px] shrink-0 items-center gap-1.5 rounded-xl border border-emerald-500/40 bg-emerald-500/15 px-3.5 py-2 text-xs font-bold text-emerald-300 transition hover:bg-emerald-500/25 active:scale-95"
      >
        <Sparkles class="h-4 w-4" aria-hidden="true" />
        <span>AI จัดตาราง</span>
      </button>
    </div>

    <!-- Split Switcher -->
    <div class="mt-3.5 flex gap-1.5 overflow-x-auto pb-1">
      {#each [...programSplits.map((s) => s.key), 'rest'] as key (key)}
        <button
          type="button"
          onclick={() => (activeSplit = key)}
          class="min-h-[38px] shrink-0 rounded-xl px-3 py-1.5 text-xs font-bold transition active:scale-95 {activeSplit ===
          key
            ? 'bg-emerald-500 text-zinc-950'
            : 'bg-[#1c1e24] text-zinc-300 hover:bg-[#252830]'}"
        >
          {key === 'rest' ? 'Rest' : getSplitMeta(key, programSplits).title}
          {#if key === scheduledSplit}
            <span class="ml-1 opacity-75">•</span>
          {/if}
        </button>
      {/each}
    </div>

    {#if activeSplit !== 'rest'}
      <!-- Progress Strip + Next Set Focus Jump -->
      <div class="mt-3.5 space-y-2 border-t border-white/[0.08] pt-3">
        <div class="flex items-center justify-between text-xs">
          <span class="text-zinc-300">ความคืบหน้าวันนี้</span>
          <span class="font-bold tabular-nums text-emerald-400">
            {completedCount}/{splitExercises.length} ท่า ({sessionPct}%)
          </span>
        </div>
        <div class="h-2 overflow-hidden rounded-full bg-zinc-800/90">
          <div
            class="h-full rounded-full bg-emerald-500 transition-all duration-300"
            style={`width: ${sessionPct}%`}
          ></div>
        </div>
        {#if nextPending}
          <button
            type="button"
            onclick={jumpToNextPendingExercise}
            class="flex min-h-[38px] w-full items-center justify-between gap-2 rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-3 py-1.5 text-left text-xs transition hover:bg-emerald-500/15 active:scale-[0.99]"
          >
            <span class="truncate font-semibold text-emerald-200">
              ถัดไป: {nextPending.exercise.name_en} (เซต {nextPending.setNumber})
            </span>
            <span class="shrink-0 font-bold text-emerald-400">ไปที่ท่านี้ →</span>
          </button>
        {/if}
      </div>

      <!-- Tool Row -->
      <div class="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          onclick={toggleTempoPacer}
          class="flex min-h-[40px] items-center gap-1.5 rounded-xl border px-3 text-xs font-semibold active:scale-95 {tempoEnabled
            ? 'border-amber-400/60 bg-amber-500/20 text-amber-200'
            : 'border-white/10 bg-[#1c1e24] text-zinc-200'}"
        >
          {#if tempoEnabled}
            <Square class="h-3.5 w-3.5 fill-current" aria-hidden="true" />
            <span>หยุดจังหวะ 3 วิ</span>
          {:else}
            <Play class="h-3.5 w-3.5 fill-current text-emerald-400" aria-hidden="true" />
            <span>จังหวะ 3 วิ</span>
          {/if}
        </button>

        <button
          type="button"
          onclick={() => (showBackpackCalc = !showBackpackCalc)}
          class="flex min-h-[40px] items-center gap-1.5 rounded-xl border px-3 text-xs font-semibold active:scale-95 {showBackpackCalc
            ? 'border-cyan-400/60 bg-cyan-500/20 text-cyan-200'
            : 'border-white/10 bg-[#1c1e24] text-zinc-200'}"
        >
          <Backpack class="h-3.5 w-3.5 text-cyan-400" aria-hidden="true" />
          <span class="tabular-nums">เป้ {backpackKg} kg</span>
        </button>

        <button
          type="button"
          onclick={toggleWakeLock}
          class="flex min-h-[40px] items-center rounded-xl border px-3 text-xs font-semibold active:scale-95 {wakeLockActive
            ? 'border-emerald-500/50 bg-emerald-500/15 text-emerald-300'
            : 'border-white/10 bg-[#1c1e24] text-zinc-300'}"
        >
          {wakeLockActive ? 'จอกันดับ: เปิด' : 'จอกันดับ'}
        </button>

        <button
          type="button"
          onclick={() => {
            soundEnabled = !soundEnabled;
            setSoundMuted(!soundEnabled);
            showToast(soundEnabled ? 'เปิดเสียงเอฟเฟกต์แล้ว' : 'ปิดเสียงเอฟเฟกต์แล้ว', 'info');
          }}
          class="flex h-10 w-10 items-center justify-center rounded-xl border border-white/10 bg-[#1c1e24] text-zinc-300 active:scale-95"
          aria-label={soundEnabled ? 'ปิดเสียงนับเวลา' : 'เปิดเสียงนับเวลา'}
        >
          {#if soundEnabled}
            <Volume2 class="h-4 w-4 text-emerald-400" aria-hidden="true" />
          {:else}
            <VolumeX class="h-4 w-4 text-zinc-500" aria-hidden="true" />
          {/if}
        </button>

        <button
          type="button"
          onclick={() => (showRules = !showRules)}
          class="ml-auto flex min-h-[40px] items-center gap-1 rounded-xl border border-white/10 bg-[#1c1e24] px-3 text-xs font-semibold text-zinc-300 active:scale-95"
        >
          <span>กฎ 3 ข้อ</span>
          {#if showRules}
            <ChevronUp class="h-3.5 w-3.5" aria-hidden="true" />
          {:else}
            <ChevronDown class="h-3.5 w-3.5" aria-hidden="true" />
          {/if}
        </button>
      </div>
    {/if}

    {#if showBackpackCalc}
      <div class="gb-inset mt-3 border-cyan-500/30 p-3 text-xs">
        <div class="flex items-center justify-between">
          <span class="font-bold text-cyan-300">คำนวณน้ำหนักกระเป๋าเป้ (ขวดน้ำถ่วง)</span>
          <span class="text-sm font-black tabular-nums text-white">รวม {backpackKg} กก.</span>
        </div>
        <div class="mt-2.5 grid grid-cols-3 gap-2 text-center">
          <div class="rounded-xl bg-[#121316] p-2">
            <div class="text-[11px] text-zinc-400">ขวด 600ml</div>
            <div class="mt-1.5 flex items-center justify-center gap-1.5">
              <button
                type="button"
                onclick={() => (bottles600ml = Math.max(0, bottles600ml - 1))}
                class="h-8 w-8 rounded-lg bg-zinc-800 font-bold"
                aria-label="ลดขวด 600ml"
              >-</button>
              <span class="w-4 font-bold tabular-nums text-white">{bottles600ml}</span>
              <button
                type="button"
                onclick={() => (bottles600ml += 1)}
                class="h-8 w-8 rounded-lg bg-zinc-800 font-bold"
                aria-label="เพิ่มขวด 600ml"
              >+</button>
            </div>
          </div>
          <div class="rounded-xl bg-[#121316] p-2">
            <div class="text-[11px] text-zinc-400">ขวด 1.5L</div>
            <div class="mt-1.5 flex items-center justify-center gap-1.5">
              <button
                type="button"
                onclick={() => (bottles1500ml = Math.max(0, bottles1500ml - 1))}
                class="h-8 w-8 rounded-lg bg-zinc-800 font-bold"
                aria-label="ลดขวด 1.5L"
              >-</button>
              <span class="w-4 font-bold tabular-nums text-white">{bottles1500ml}</span>
              <button
                type="button"
                onclick={() => (bottles1500ml += 1)}
                class="h-8 w-8 rounded-lg bg-zinc-800 font-bold"
                aria-label="เพิ่มขวด 1.5L"
              >+</button>
            </div>
          </div>
          <div class="rounded-xl bg-[#121316] p-2">
            <div class="text-[11px] text-zinc-400">เป้เปล่า (กก.)</div>
            <input
              type="number"
              step="0.1"
              bind:value={emptyBagKg}
              aria-label="น้ำหนักเป้เปล่ากิโลกรัม"
              class="mt-1.5 w-16 rounded-lg border border-white/10 bg-[#070709] py-1 text-center font-bold tabular-nums text-white"
            />
          </div>
        </div>
      </div>
    {/if}

    {#if showRules}
      <div class="gb-inset mt-3 space-y-1.5 p-3 text-xs leading-relaxed text-zinc-300">
        <p><strong class="text-emerald-400">1. ลงช้า 3 วิ:</strong> นับ 1-2-3 ตอนหย่อนตัว ค้าง 1 วิ แล้วดัน/ดึงขึ้น</p>
        <p><strong class="text-emerald-400">2. เล่นถึงจุดล้า:</strong> ถ้าครบเป้าแล้วยังชิล ให้ต่อจนเหลือแรงอีก 1-2 ครั้ง</p>
        <p><strong class="text-emerald-400">3. เกนเนอร์หลังเล่น:</strong> ชง BAAM MASS SOY XXXXL ดื่มทันที + กินครบ 3 มื้อ</p>
      </div>
    {/if}
  </section>

  <!-- Live 3-Second Tempo Pacer Bar -->
  {#if tempoEnabled}
    {@const phase = TEMPO_PHASES[tempoBeat]}
    <div class="sticky top-16 z-20 rounded-2xl border p-3.5 shadow-xl backdrop-blur-md {phase.color}">
      <div class="flex items-center justify-between">
        <div>
          <p class="text-[11px] font-semibold uppercase tracking-wider opacity-85">
            3-Second Tempo Pacer
          </p>
          <p class="text-2xl font-black tracking-tight">{phase.label}</p>
        </div>
        <div class="flex items-center gap-2">
          {#each TEMPO_PHASES as _, i}
            <span
              class="h-3 w-3 rounded-full transition-all {i === tempoBeat
                ? 'scale-125 bg-white shadow'
                : 'bg-white/25'}"
            ></span>
          {/each}
        </div>
      </div>
    </div>
  {/if}

  <!-- Rest Day Screen -->
  {#if activeSplit === 'rest'}
    <div class="gb-card p-6 text-center">
      <div class="mx-auto flex h-14 w-14 items-center justify-center rounded-2xl bg-emerald-500/15 text-emerald-400">
        <Flame class="h-7 w-7" aria-hidden="true" />
      </div>
      <h2 class="mt-3 text-xl font-bold text-white">วันนี้เป็นวันพักฟื้นกล้ามเนื้อ</h2>
      <p class="mt-1.5 text-xs leading-relaxed text-zinc-300">
        กล้ามเนื้อโตตอนพักและตอนกินถึง อย่าลืมบันทึกข้าว 3 มื้อ + เกนเนอร์ในแท็บ "สาย Bulk"
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <button
          type="button"
          onclick={() => activeTab.set('bulk')}
          class="gb-btn-primary px-4 text-xs"
        >
          ไปบันทึกอาหารสาย Bulk
        </button>
        {#each programSplits.slice(0, 2) as sp (sp.key)}
          <button
            type="button"
            onclick={() => (activeSplit = sp.key)}
            class="gb-btn-secondary px-4 text-xs"
          >
            เล่น {sp.title} ชดเชย
          </button>
        {/each}
      </div>
    </div>
  {:else}
    <!-- Exercise Cards -->
    <div class="space-y-4">
      {#each splitExercises as ex (ex.id)}
        {@const sets = getSets(ex)}
        {@const prev = getPreviousLog(ex.id)}
        {@const fatigue = getFatigue(ex)}
        {@const suggestion = evaluateProgression(ex, $appState.workout_logs)}
        {@const unitLabel = ex.metric_type === 'hold_seconds' ? 'วิ' : ex.per_side ? 'ครั้ง/ข้าง' : 'ครั้ง'}
        {@const allDone = sets.length > 0 && sets.every((s) => s.completed)}

        <article
          id={`ex-${ex.id}`}
          class="gb-card p-4 transition duration-300 {allDone
            ? 'border-emerald-500/45 bg-[#0e1915]'
            : highlightedExId === ex.id
              ? 'border-cyan-400 ring-2 ring-cyan-400/35'
              : ''}"
        >
          <div class="flex items-start justify-between gap-2.5">
            <div class="min-w-0">
              <div class="flex flex-wrap items-center gap-1.5">
                <span class="rounded-lg bg-white/[0.06] px-2 py-0.5 text-[11px] font-medium text-zinc-200">
                  {ex.muscle_group}
                </span>
                <span class="rounded-lg bg-emerald-500/15 px-2 py-0.5 text-[11px] font-semibold tabular-nums text-emerald-300">
                  Tier {ex.current_tier_index + 1}/{ex.tiers.length}
                </span>
                <button
                  type="button"
                  onclick={() => (formModalExercise = ex)}
                  class="flex items-center gap-1 rounded-lg border border-rose-500/35 bg-rose-500/15 px-2.5 py-0.5 text-[11px] font-semibold text-rose-200 transition hover:bg-rose-500/25 active:scale-95"
                >
                  <PlayCircle class="h-3.5 w-3.5 text-rose-400" aria-hidden="true" />
                  <span>คลิป / วิธีทำ</span>
                </button>
              </div>
              <h2 class="mt-2 text-lg font-extrabold tracking-tight text-white">
                {ex.name_en} <span class="text-sm font-normal text-zinc-400">({ex.name_th})</span>
              </h2>
              <p class="mt-0.5 text-xs font-medium text-emerald-400">
                ท่าปัจจุบัน: {ex.tiers[ex.current_tier_index] ?? ex.name_en}
              </p>
            </div>

            <div class="gb-inset shrink-0 px-3 py-2 text-right">
              <div class="text-[11px] text-zinc-400">เป้าหมาย</div>
              <div class="text-sm font-extrabold tabular-nums text-white">
                {ex.target_sets} × {ex.target_min === ex.target_max
                  ? ex.target_min
                  : `${ex.target_min}-${ex.target_max}`} {unitLabel}
              </div>
            </div>
          </div>

          {#if ex.notes}
            <p class="mt-2 text-xs leading-relaxed text-zinc-400">{ex.notes}</p>
          {/if}

          {#if prev}
            <div class="gb-inset mt-2.5 flex items-center justify-between gap-2 px-3 py-2 text-xs">
              <span class="text-zinc-400">
                รอบที่แล้ว ({prev.workout_date}):
                <strong class="tabular-nums text-zinc-200">
                  {prev.sets_data.map((s) => s.value).join(' / ')} {ex.metric_type === 'hold_seconds' ? 'วิ' : 'ครั้ง'}
                </strong>
              </span>
              <span class="rounded-md bg-white/[0.06] px-2 py-0.5 text-[11px] text-zinc-300">
                {prev.fatigue === 'easy' ? 'ชิล' : prev.fatigue === 'good' ? 'กำลังดี' : 'หมดแรง'}
              </span>
            </div>
          {/if}

          {#if suggestion}
            <div class="mt-2.5 flex items-center justify-between gap-2 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs text-amber-200">
              <div class="flex items-start gap-2">
                <Sparkles class="mt-0.5 h-4 w-4 shrink-0 text-amber-400" aria-hidden="true" />
                <span>{suggestion.message}</span>
              </div>
              {#if suggestion.canUpgradeTier}
                <button
                  type="button"
                  onclick={() => {
                    upgradeExerciseTier(ex.id);
                    showToast(`อัปเกรด Tier ท่า ${ex.name_en} แล้ว!`, 'success');
                  }}
                  class="min-h-[36px] shrink-0 rounded-xl bg-amber-400 px-3 py-1.5 text-xs font-extrabold text-zinc-950 active:scale-95"
                >
                  อัป Tier
                </button>
              {:else if suggestion.canIncreaseReps}
                <button
                  type="button"
                  onclick={() => {
                    bumpExerciseTargetMax(ex.id, ex.metric_type === 'hold_seconds' ? 10 : 2);
                    showToast(`เพิ่มเป้าท่า ${ex.name_en} แล้ว!`, 'success');
                  }}
                  class="min-h-[36px] shrink-0 rounded-xl bg-amber-400 px-3 py-1.5 text-xs font-extrabold text-zinc-950 active:scale-95"
                >
                  เพิ่มเป้า
                </button>
              {/if}
            </div>
          {/if}

          <!-- Set Rows -->
          <div class="mt-3 space-y-2">
            {#each sets as setItem, idx (setItem.set_number)}
              {@const isHoldingThis = holdExerciseId === ex.id && holdSetIndex === idx}
              <div
                class="flex min-h-[56px] items-center justify-between gap-2 rounded-xl border px-3 py-2 transition {setItem.completed
                  ? 'border-emerald-500/45 bg-emerald-500/10'
                  : 'border-white/[0.06] bg-[#0b0c0e]'}"
              >
                <span class="w-12 text-xs font-bold tabular-nums text-zinc-400">
                  เซต {setItem.set_number}
                </span>

                <div class="flex items-center gap-2">
                  <button
                    type="button"
                    onclick={() => updateSetValue(ex, idx, -1)}
                    class="flex h-11 w-11 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-200 active:scale-90"
                    aria-label={`ลดจำนวนเซต ${setItem.set_number}`}
                  >
                    <Minus class="h-4 w-4" aria-hidden="true" />
                  </button>

                  <div class="min-w-[68px] text-center">
                    <span class="text-lg font-black tabular-nums text-white">
                      {isHoldingThis ? holdSecondsLeft : setItem.value}
                    </span>
                    <span class="ml-0.5 text-[11px] text-zinc-400">
                      {ex.metric_type === 'hold_seconds' ? 'วิ' : 'ครั้ง'}
                    </span>
                  </div>

                  <button
                    type="button"
                    onclick={() => updateSetValue(ex, idx, 1)}
                    class="flex h-11 w-11 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-200 active:scale-90"
                    aria-label={`เพิ่มจำนวนเซต ${setItem.set_number}`}
                  >
                    <Plus class="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>

                <div class="flex items-center gap-1.5">
                  {#if ex.metric_type === 'hold_seconds'}
                    <button
                      type="button"
                      onclick={() =>
                        isHoldingThis ? stopHoldTimer() : startHoldTimer(ex, idx, setItem.value)}
                      class="flex h-11 items-center gap-1 rounded-xl px-3 text-xs font-bold active:scale-95 {isHoldingThis
                        ? 'bg-amber-400 text-zinc-950'
                        : 'bg-[#1c1e24] text-cyan-300'}"
                    >
                      <Timer class="h-4 w-4" aria-hidden="true" />
                      <span>{isHoldingThis ? 'หยุด' : 'จับ'}</span>
                    </button>
                  {/if}

                  <button
                    type="button"
                    onclick={() => markSetDone(ex, idx)}
                    aria-pressed={setItem.completed}
                    class="flex h-11 w-14 items-center justify-center rounded-xl font-bold transition active:scale-90 {setItem.completed
                      ? 'bg-emerald-500 text-zinc-950 shadow-md shadow-emerald-500/20'
                      : 'bg-[#1c1e24] text-zinc-300 hover:bg-[#252830]'}"
                    aria-label={`ติ๊กจบเซต ${setItem.set_number}`}
                  >
                    <Check class="h-5 w-5 stroke-[2.75]" aria-hidden="true" />
                  </button>
                </div>
              </div>
            {/each}
          </div>

          <!-- Post-Exercise Fatigue Rating -->
          <div class="mt-3 flex items-center justify-between gap-2 border-t border-white/[0.06] pt-3">
            <span class="text-xs font-medium text-zinc-400">ความล้าท่านี้:</span>
            <div class="grid grid-cols-3 gap-1.5">
              {#each [
                { key: 'easy', label: 'ชิล', cls: 'bg-sky-500 text-zinc-950' },
                { key: 'good', label: 'กำลังดี', cls: 'bg-emerald-500 text-zinc-950' },
                { key: 'exhausted', label: 'หมดแรง', cls: 'bg-rose-500 text-white' }
              ] as opt (opt.key)}
                <button
                  type="button"
                  onclick={() => setFatigueRating(ex, opt.key as FatigueRating)}
                  class="min-h-[36px] rounded-xl px-3 py-1.5 text-xs font-bold transition active:scale-95 {fatigue ===
                  opt.key
                    ? opt.cls
                    : 'bg-[#1c1e24] text-zinc-400 hover:text-zinc-200'}"
                >
                  {opt.label}
                </button>
              {/each}
            </div>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

<!-- Floating Rest Timer Bar -->
{#if restRunning}
  <div class="fixed inset-x-0 bottom-[calc(5.1rem+env(safe-area-inset-bottom))] z-40 mx-auto max-w-md px-3.5">
    <div class="overflow-hidden rounded-2xl border border-emerald-500/40 bg-[#121316]/95 shadow-2xl backdrop-blur-md">
      <div class="flex items-center justify-between gap-2 p-3">
        <div class="flex items-center gap-2.5">
          <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/20 text-emerald-400">
            <Clock class="h-5 w-5" aria-hidden="true" />
          </div>
          <div>
            <div class="text-[11px] font-medium text-zinc-400">พักระหว่างเซต ({restTargetSeconds} วิ)</div>
            <div class="text-2xl font-black tabular-nums text-white">{formatMMSS(restSecondsLeft)}</div>
          </div>
        </div>

        <div class="flex items-center gap-1.5">
          <button
            type="button"
            onclick={() => adjustRest(-15)}
            class="min-h-[40px] rounded-xl bg-[#1c1e24] px-2.5 text-xs font-bold text-zinc-200 active:scale-95"
          >
            -15s
          </button>
          <button
            type="button"
            onclick={() => adjustRest(15)}
            class="min-h-[40px] rounded-xl bg-[#1c1e24] px-2.5 text-xs font-bold text-zinc-200 active:scale-95"
          >
            +15s
          </button>
          <button
            type="button"
            onclick={() => startRestTimer(restTargetSeconds === 90 ? 120 : 90)}
            class="flex h-10 w-10 items-center justify-center rounded-xl bg-[#1c1e24] text-emerald-300 active:scale-95"
            aria-label="สลับเวลาพัก 90 หรือ 120 วินาที"
          >
            <RotateCcw class="h-4 w-4" aria-hidden="true" />
          </button>
          <button
            type="button"
            onclick={() => stopRestTimer(false)}
            class="min-h-[40px] rounded-xl bg-rose-500/20 px-3 text-xs font-bold text-rose-200 active:scale-95"
          >
            ข้าม
          </button>
        </div>
      </div>
      <div class="h-1 bg-zinc-800">
        <div
          class="h-full bg-emerald-400 transition-all duration-300"
          style={`width: ${restProgressPct}%`}
        ></div>
      </div>
    </div>
  </div>
{/if}

<AiPlanWizardModal
  open={aiWizardOpen}
  onclose={() => (aiWizardOpen = false)}
  onapplied={(firstSplitKey) => {
    draftSets = {};
    draftFatigue = {};
    activeSplit = firstSplitKey ?? programSplits[0]?.key ?? 'rest';
    showToast('นำตารางใหม่จาก AI เข้าแอปแล้ว!', 'success');
  }}
/>

<ExerciseFormModal
  exercise={formModalExercise}
  onclose={() => (formModalExercise = null)}
/>

<CelebrationModal
  open={celebrationOpen}
  streak={game.streak}
  level={game.level}
  rankTitle={game.rankTitle}
  totalXp={game.totalXp}
  splitTitle={activeMeta.title}
  onclose={() => (celebrationOpen = false)}
/>

<QuestsModal open={questsOpen} onclose={() => (questsOpen = false)} />
