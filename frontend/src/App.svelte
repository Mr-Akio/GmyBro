<script lang="ts">
  import { BarChart3, Cloud, Dumbbell, Flame, Gem, Settings2, Utensils } from 'lucide-svelte';
  import ActiveWorkout from './components/ActiveWorkout.svelte';
  import BulkTracker from './components/BulkTracker.svelte';
  import ProgressDashboard from './components/ProgressDashboard.svelte';
  import QuestsModal from './components/QuestsModal.svelte';
  import RoutineEditor from './components/RoutineEditor.svelte';
  import SyncSettingsModal from './components/SyncSettingsModal.svelte';
  import { computeGameSummary } from './lib/gamification';
  import { appState, syncStatus } from './lib/store';

  type TabKey = 'workout' | 'bulk' | 'stats' | 'routines';
  let activeTab = $state<TabKey>('workout');
  let syncModalOpen = $state(false);
  let questsModalOpen = $state(false);

  const game = $derived(computeGameSummary($appState));
</script>

<div class="mx-auto min-h-dvh max-w-md bg-zinc-950 text-zinc-100">
  <!-- Top App Bar (normal flow so iOS status-bar blur never overlaps it) -->
  <header class="flex items-center justify-between gap-2 border-b border-zinc-900 bg-zinc-950 px-3 pt-[max(0.75rem,env(safe-area-inset-top))] pb-3">
    <div class="flex items-center gap-2">
      <div class="flex h-8 w-8 items-center justify-center rounded-xl bg-emerald-500 font-black text-zinc-950">
        G
      </div>
      <div>
        <span class="text-sm font-black tracking-tight text-white">GmyBro</span>
        <span class="ml-1 rounded bg-zinc-800 px-1.5 py-0.5 text-[10px] font-bold text-emerald-400">
          Lv.{game.level}
        </span>
      </div>
    </div>

    <div class="flex items-center gap-1.5">
      <!-- Duolingo HUD Pill (Streak + Gems + Quests trigger) -->
      <button
        type="button"
        onclick={() => (questsModalOpen = true)}
        class="flex items-center gap-2 rounded-xl border border-zinc-800 bg-zinc-900 px-2.5 py-1.5 text-xs font-bold active:scale-95"
        title="ภารกิจประจำวัน & Streak Freeze"
      >
        <span class="flex items-center gap-0.5 text-orange-400">
          <Flame class="h-3.5 w-3.5 {game.todayActive ? 'fill-orange-400' : ''}" />
          {game.streak}
        </span>
        <span class="flex items-center gap-0.5 text-sky-400">
          <Gem class="h-3.5 w-3.5" />
          {game.gems}
        </span>
      </button>

      <button
        type="button"
        onclick={() => (syncModalOpen = true)}
        class="flex items-center gap-1 rounded-xl border border-zinc-800 bg-zinc-900 px-2.5 py-1.5 text-xs font-medium text-zinc-300 active:scale-95"
      >
      <Cloud
        class="h-3.5 w-3.5 {$syncStatus.state === 'syncing'
          ? 'animate-pulse text-amber-400'
          : $appState.sync.token
            ? 'text-emerald-400'
            : 'text-zinc-500'}"
      />
      <span>
        {#if $syncStatus.state === 'syncing'}
          กำลังซิงก์...
        {:else if $appState.sync.token}
          {$appState.sync.pendingSync ? 'รอซิงก์' : 'ซิงก์แล้ว'}
        {:else}
          ออฟไลน์
        {/if}
      </span>
    </button>
    </div>
  </header>

  <!-- Main Content -->
  <main class="px-3 pt-3">
    {#if activeTab === 'workout'}
      <ActiveWorkout />
    {:else if activeTab === 'bulk'}
      <BulkTracker />
    {:else if activeTab === 'stats'}
      <ProgressDashboard />
    {:else}
      <RoutineEditor />
    {/if}
  </main>

  <!-- Bottom Mobile Tab Bar -->
  <nav class="fixed inset-x-0 bottom-0 z-30 mx-auto max-w-md border-t border-zinc-800/80 bg-zinc-950/95 px-2 pt-2 pb-[max(0.65rem,env(safe-area-inset-bottom))] backdrop-blur">
    <div class="grid grid-cols-4 gap-1">
      {#each [
        { key: 'workout', label: 'เล่นวันนี้', icon: Dumbbell },
        { key: 'bulk', label: 'สาย Bulk', icon: Utensils },
        { key: 'stats', label: 'สถิติ', icon: BarChart3 },
        { key: 'routines', label: 'ตารางฝึก', icon: Settings2 }
      ] as tab (tab.key)}
        {@const Icon = tab.icon}
        <button
          type="button"
          onclick={() => (activeTab = tab.key as TabKey)}
          class="flex flex-col items-center justify-center gap-1 rounded-xl py-1.5 text-[11px] font-semibold transition active:scale-95 {activeTab ===
          tab.key
            ? 'bg-emerald-500/15 text-emerald-400'
            : 'text-zinc-500 hover:text-zinc-300'}"
        >
          <Icon class="h-5 w-5" />
          <span>{tab.label}</span>
        </button>
      {/each}
    </div>
  </nav>
</div>

<SyncSettingsModal open={syncModalOpen} onclose={() => (syncModalOpen = false)} />
<QuestsModal open={questsModalOpen} onclose={() => (questsModalOpen = false)} />
