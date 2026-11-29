<script lang="ts">
  import { fly, fade } from 'svelte/transition';
  import {
    AlertTriangle,
    BarChart3,
    CheckCircle2,
    Cloud,
    Dumbbell,
    Flame,
    Gem,
    Info,
    Settings2,
    Sparkles,
    Utensils
  } from 'lucide-svelte';
  import ActiveWorkout from './components/ActiveWorkout.svelte';
  import BulkTracker from './components/BulkTracker.svelte';
  import ProgressDashboard from './components/ProgressDashboard.svelte';
  import QuestsModal from './components/QuestsModal.svelte';
  import RoutineEditor from './components/RoutineEditor.svelte';
  import SyncSettingsModal from './components/SyncSettingsModal.svelte';
  import { unlockAudio } from './lib/audio';
  import { computeGameSummary } from './lib/gamification';
  import {
    activeTab,
    appState,
    syncStatus,
    toastNotice,
    xpBurst,
    type AppTabKey
  } from './lib/store';

  let syncModalOpen = $state(false);
  let questsModalOpen = $state(false);

  const game = $derived(computeGameSummary($appState));
  const claimableCount = $derived(
    game.dailyQuests.filter((q) => q.completed && !q.claimed).length
  );
</script>

<svelte:window onpointerdown={unlockAudio} />

<div class="mx-auto min-h-dvh max-w-md bg-[#070709] text-zinc-100">
  <!-- Top App Bar (safe-area aware, clean 44px touch targets) -->
  <header class="sticky top-0 z-30 flex items-center justify-between gap-2 border-b border-white/[0.06] bg-[#070709]/92 px-3.5 pt-[max(0.75rem,env(safe-area-inset-top))] pb-3 backdrop-blur-md">
    <div class="flex items-center gap-2.5">
      <div class="flex h-9 w-9 items-center justify-center rounded-xl bg-emerald-500 text-base font-black text-[#03150e] shadow-sm shadow-emerald-500/20">
        G
      </div>
      <div>
        <div class="flex items-center gap-1.5">
          <span class="text-base font-extrabold tracking-tight text-white">Gym Bro</span>
          <span class="rounded-md border border-emerald-500/30 bg-emerald-500/15 px-1.5 py-0.5 text-[11px] font-bold tabular-nums text-emerald-300">
            Lv.{game.level}
          </span>
        </div>
        <p class="text-[11px] leading-tight text-zinc-400">{game.rankTitle}</p>
      </div>
    </div>

    <div class="relative flex items-center gap-2">
      <!-- Duolingo HUD Pill (Streak + Gems + Quests trigger) -->
      <button
        type="button"
        onclick={() => (questsModalOpen = true)}
        class="relative flex min-h-[40px] items-center gap-2.5 rounded-xl border border-white/[0.08] bg-[#121316] px-3 py-1.5 text-xs font-bold transition hover:border-white/15 active:scale-95"
        aria-label="เปิดภารกิจประจำวันและ Streak Freeze"
      >
        <span class="flex items-center gap-1 tabular-nums text-orange-400">
          <Flame class="h-3.5 w-3.5 {game.todayActive ? 'fill-orange-400' : ''}" aria-hidden="true" />
          {game.streak}
        </span>
        <span class="h-3 w-px bg-white/10" aria-hidden="true"></span>
        <span class="flex items-center gap-1 tabular-nums text-sky-400">
          <Gem class="h-3.5 w-3.5" aria-hidden="true" />
          {game.gems}
        </span>
        {#if claimableCount > 0}
          <span
            class="absolute -top-1.5 -right-1.5 flex h-4 min-w-[16px] items-center justify-center rounded-full bg-amber-400 px-1 text-[10px] font-black text-zinc-950 shadow"
            title="มีภารกิจพร้อมกดรับรางวัล"
          >
            {claimableCount}
          </span>
        {/if}
      </button>

      <button
        type="button"
        onclick={() => (syncModalOpen = true)}
        class="flex min-h-[40px] items-center gap-1.5 rounded-xl border border-white/[0.08] bg-[#121316] px-3 py-1.5 text-xs font-semibold text-zinc-200 transition hover:border-white/15 active:scale-95"
        aria-label="ตั้งค่าซิงก์ Cloud และข้อมูลสำรอง"
      >
        <Cloud
          class="h-3.5 w-3.5 {$syncStatus.state === 'syncing'
            ? 'animate-pulse text-amber-400'
            : $syncStatus.state === 'error'
              ? 'text-rose-400'
              : $appState.sync.token
                ? 'text-emerald-400'
                : 'text-zinc-400'}"
          aria-hidden="true"
        />
        <span>
          {#if $syncStatus.state === 'syncing'}
            ซิงก์...
          {:else if $appState.sync.token}
            {$appState.sync.pendingSync ? 'รอซิงก์' : 'ซิงก์แล้ว'}
          {:else}
            ออฟไลน์
          {/if}
        </span>
      </button>

      <!-- Floating +XP Reward Pop -->
      {#if $xpBurst}
        {#key $xpBurst.id}
          <div
            in:fly={{ y: 12, duration: 220 }}
            out:fade={{ duration: 180 }}
            class="pointer-events-none absolute top-11 right-2 z-40 flex items-center gap-1 rounded-full border border-emerald-400/50 bg-emerald-500 px-2.5 py-1 text-[11px] font-black text-zinc-950 shadow-lg shadow-emerald-500/25"
          >
            <Sparkles class="h-3 w-3" aria-hidden="true" />
            <span>{$xpBurst.label}</span>
          </div>
        {/key}
      {/if}
    </div>
  </header>

  <!-- Main Content -->
  <main class="px-3.5 pt-3.5 pb-6">
    {#if $activeTab === 'workout'}
      <ActiveWorkout />
    {:else if $activeTab === 'bulk'}
      <BulkTracker />
    {:else if $activeTab === 'stats'}
      <ProgressDashboard />
    {:else}
      <RoutineEditor />
    {/if}
  </main>

  <!-- Global Non-Blocking Feedback Toast -->
  {#if $toastNotice}
    {#key $toastNotice.id}
      <div
        role="status"
        aria-live="polite"
        in:fly={{ y: 14, duration: 180 }}
        out:fade={{ duration: 140 }}
        class="pointer-events-none fixed inset-x-0 bottom-[calc(5.2rem+env(safe-area-inset-bottom))] z-40 mx-auto flex max-w-md justify-center px-4"
      >
        <div
          class="flex items-center gap-2 rounded-2xl border px-4 py-2.5 text-xs font-semibold shadow-2xl backdrop-blur-md {$toastNotice.tone ===
          'error'
            ? 'border-rose-500/40 bg-rose-950/95 text-rose-100'
            : $toastNotice.tone === 'warning'
              ? 'border-amber-500/40 bg-amber-950/95 text-amber-100'
              : $toastNotice.tone === 'info'
                ? 'border-cyan-500/40 bg-zinc-900/95 text-cyan-100'
                : 'border-emerald-500/40 bg-[#0d1c16]/95 text-emerald-100'}"
        >
          {#if $toastNotice.tone === 'error' || $toastNotice.tone === 'warning'}
            <AlertTriangle class="h-4 w-4 shrink-0 text-amber-400" aria-hidden="true" />
          {:else if $toastNotice.tone === 'info'}
            <Info class="h-4 w-4 shrink-0 text-cyan-400" aria-hidden="true" />
          {:else}
            <CheckCircle2 class="h-4 w-4 shrink-0 text-emerald-400" aria-hidden="true" />
          {/if}
          <span>{$toastNotice.message}</span>
        </div>
      </div>
    {/key}
  {/if}

  <!-- Bottom Mobile Tab Bar -->
  <nav
    aria-label="เมนูหลัก"
    class="fixed inset-x-0 bottom-0 z-30 mx-auto max-w-md border-t border-white/[0.08] bg-[#070709]/95 px-2.5 pt-1.5 pb-[max(0.65rem,env(safe-area-inset-bottom))] backdrop-blur-lg"
  >
    <div class="grid grid-cols-4 gap-1.5">
      {#each [
        { key: 'workout', label: 'เล่นวันนี้', icon: Dumbbell },
        { key: 'bulk', label: 'สาย Bulk', icon: Utensils },
        { key: 'stats', label: 'สถิติ', icon: BarChart3 },
        { key: 'routines', label: 'ตารางฝึก', icon: Settings2 }
      ] as tab (tab.key)}
        {@const Icon = tab.icon}
        {@const isActive = $activeTab === tab.key}
        <button
          type="button"
          onclick={() => activeTab.set(tab.key as AppTabKey)}
          aria-current={isActive ? 'page' : undefined}
          class="relative flex min-h-[50px] flex-col items-center justify-center gap-1 rounded-xl py-1.5 text-[11px] font-bold transition active:scale-95 {isActive
            ? 'bg-emerald-500/15 text-emerald-300'
            : 'text-zinc-400 hover:bg-white/[0.04] hover:text-zinc-200'}"
        >
          {#if isActive}
            <span class="absolute top-1 h-0.5 w-6 rounded-full bg-emerald-400" aria-hidden="true"></span>
          {/if}
          <Icon class="h-5 w-5" aria-hidden="true" />
          <span>{tab.label}</span>
        </button>
      {/each}
    </div>
  </nav>
</div>

<SyncSettingsModal open={syncModalOpen} onclose={() => (syncModalOpen = false)} />
<QuestsModal open={questsModalOpen} onclose={() => (questsModalOpen = false)} />
