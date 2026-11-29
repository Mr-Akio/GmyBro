<script lang="ts">
  import { BarChart3, Cloud, Dumbbell, Settings2, Utensils } from 'lucide-svelte';
  import ActiveWorkout from './components/ActiveWorkout.svelte';
  import BulkTracker from './components/BulkTracker.svelte';
  import ProgressDashboard from './components/ProgressDashboard.svelte';
  import RoutineEditor from './components/RoutineEditor.svelte';
  import SyncSettingsModal from './components/SyncSettingsModal.svelte';
  import { appState, syncStatus } from './lib/store';

  type TabKey = 'workout' | 'bulk' | 'stats' | 'routines';
  let activeTab = $state<TabKey>('workout');
  let syncModalOpen = $state(false);
</script>

<div class="mx-auto min-h-dvh max-w-md bg-zinc-950 text-zinc-100">
  <!-- Fixed Top App Bar (stays sharp below status bar & never disappears on scroll) -->
  <header class="fixed inset-x-0 top-0 z-30 mx-auto flex max-w-md items-center justify-between border-b border-zinc-800/80 bg-zinc-950 px-4 pt-[max(0.75rem,env(safe-area-inset-top))] pb-3">
    <div class="flex items-center gap-2">
      <div class="flex h-8 w-8 items-center justify-center rounded-xl bg-emerald-500 font-black text-zinc-950">
        G
      </div>
      <div>
        <span class="text-base font-black tracking-tight text-white">GmyBro</span>
        <span class="ml-1.5 rounded-md bg-zinc-800 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-400">
          BULK
        </span>
      </div>
    </div>

    <button
      type="button"
      onclick={() => (syncModalOpen = true)}
      class="flex items-center gap-1.5 rounded-xl border border-zinc-800 bg-zinc-900 px-3 py-1.5 text-xs font-medium text-zinc-300 active:scale-95"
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
  </header>

  <!-- Main Content -->
  <main class="px-3 pt-[calc(4.5rem+env(safe-area-inset-top))]">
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
