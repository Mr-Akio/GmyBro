<script lang="ts">
  import { Flame, Gem, Gift, Shield, Snowflake, Sparkles, X } from 'lucide-svelte';
  import { playQuestReward } from '../lib/audio';
  import { computeGameSummary, STREAK_FREEZE_COST_GEMS } from '../lib/gamification';
  import {
    appState,
    buyStreakFreeze,
    claimDailyQuest,
    useStreakFreezeOnDate
  } from '../lib/store';
  import BroMascot from './BroMascot.svelte';

  interface Props {
    open: boolean;
    onclose: () => void;
  }

  let { open, onclose }: Props = $props();

  const game = $derived(computeGameSummary($appState));
  let shopMsg = $state('');

  function handleClaim(claimKey: string) {
    claimDailyQuest(claimKey);
    playQuestReward();
  }

  function handleBuyFreeze() {
    if (buyStreakFreeze(game.gems)) {
      playQuestReward();
      shopMsg = 'ซื้อ Streak Freeze +1 เรียบร้อย!';
    } else {
      shopMsg = `เพชรยังไม่พอ (ต้องใช้ ${STREAK_FREEZE_COST_GEMS} 💎)`;
    }
    setTimeout(() => (shopMsg = ''), 2500);
  }

  function handleProtectYesterday() {
    useStreakFreezeOnDate(game.yesterdayDate);
    playQuestReward();
    shopMsg = 'ใช้ Streak Freeze ปกป้องสตรีคเมื่อวานแล้ว!';
    setTimeout(() => (shopMsg = ''), 2500);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-2 backdrop-blur-sm sm:items-center">
    <div class="flex max-h-[88dvh] w-full max-w-md flex-col rounded-2xl border border-zinc-800 bg-zinc-900 shadow-2xl">
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-zinc-800 p-4">
        <div class="flex items-center gap-2.5">
          <BroMascot mood={game.mascotMood} size={44} />
          <div>
            <div class="flex items-center gap-1.5">
              <span class="text-sm font-black text-white">Lv.{game.level} {game.rankTitle}</span>
              <span class="rounded-md bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-bold text-emerald-300">
                {game.totalXp} XP
              </span>
            </div>
            <p class="mt-0.5 text-[11px] text-zinc-400">{game.mascotMessage}</p>
          </div>
        </div>
        <button
          type="button"
          onclick={onclose}
          class="rounded-xl bg-zinc-800 p-1.5 text-zinc-400 hover:text-white"
        >
          <X class="h-5 w-5" />
        </button>
      </div>

      <div class="flex-1 space-y-4 overflow-y-auto p-4 text-xs">
        <!-- Level XP Bar -->
        <div class="rounded-xl border border-zinc-800 bg-zinc-950/70 p-3">
          <div class="flex items-center justify-between text-[11px]">
            <span class="font-semibold text-zinc-300">ความคืบหน้าสู่ Lv.{game.level + 1}</span>
            <span class="font-mono text-emerald-400">{game.xpInLevel} / {game.xpForNextLevel} XP</span>
          </div>
          <div class="mt-2 h-2.5 overflow-hidden rounded-full bg-zinc-800">
            <div
              class="h-full rounded-full bg-gradient-to-r from-emerald-500 to-cyan-400 transition-all"
              style={`width: ${game.levelProgressPct}%`}
            ></div>
          </div>
        </div>

        <!-- Yesterday Streak Freeze Rescue Banner -->
        {#if game.yesterdayCanFreeze}
          <div class="flex items-center justify-between gap-2 rounded-xl border border-cyan-500/40 bg-cyan-500/10 p-3">
            <div class="flex items-center gap-2">
              <Snowflake class="h-5 w-5 shrink-0 text-cyan-300" />
              <div>
                <div class="font-bold text-cyan-200">เมื่อวาน ({game.yesterdayDate}) พลาดไปนิดเดียว!</div>
                <div class="text-[11px] text-cyan-300/80">ใช้ Streak Freeze เพื่อไม่ให้ไฟสตรีคดับได้</div>
              </div>
            </div>
            <button
              type="button"
              onclick={handleProtectYesterday}
              class="shrink-0 rounded-xl bg-cyan-400 px-3 py-2 text-[11px] font-black text-zinc-950 active:scale-95"
            >
              ใช้เกราะ
            </button>
          </div>
        {/if}

        <!-- Daily Quests (3 Quests) -->
        <div>
          <div class="mb-2 flex items-center justify-between">
            <span class="flex items-center gap-1.5 font-bold text-white">
              <Gift class="h-4 w-4 text-amber-400" />
              ภารกิจประจำวัน ({game.questsCompletedCount}/3)
            </span>
            <span class="text-[11px] text-zinc-400">รีเซ็ตทุกเที่ยงคืน</span>
          </div>

          <div class="space-y-2">
            {#each game.dailyQuests as q (q.id)}
              {@const pct = Math.min(100, Math.round((q.progress / q.target) * 100))}
              <div
                class="rounded-xl border p-3 {q.claimed
                  ? 'border-emerald-500/30 bg-emerald-950/20'
                  : q.completed
                    ? 'border-amber-400/50 bg-amber-500/10'
                    : 'border-zinc-800 bg-zinc-950/70'}"
              >
                <div class="flex items-center justify-between gap-2">
                  <div class="font-semibold text-white">{q.title}</div>
                  {#if q.claimed}
                    <span class="rounded-lg bg-emerald-500/20 px-2 py-1 text-[10px] font-bold text-emerald-300">
                      รับแล้ว ✓
                    </span>
                  {:else if q.completed}
                    <button
                      type="button"
                      onclick={() => handleClaim(q.claimKey)}
                      class="shrink-0 rounded-xl bg-amber-400 px-3 py-1.5 text-[11px] font-black text-zinc-950 active:scale-95"
                    >
                      รับ +{q.xpReward} XP · +{q.gemReward}💎
                    </button>
                  {:else}
                    <span class="shrink-0 text-[11px] font-bold text-zinc-400">
                      {q.progress}/{q.target}
                    </span>
                  {/if}
                </div>
                <div class="mt-2 h-1.5 overflow-hidden rounded-full bg-zinc-800">
                  <div
                    class="h-full rounded-full {q.completed ? 'bg-amber-400' : 'bg-emerald-500'} transition-all"
                    style={`width: ${pct}%`}
                  ></div>
                </div>
              </div>
            {/each}
          </div>
        </div>

        <!-- Streak & Freeze Shop -->
        <div class="rounded-xl border border-zinc-800 bg-zinc-950 p-3">
          <div class="flex items-center justify-between">
            <div class="flex items-center gap-3">
              <div class="flex items-center gap-1 font-bold text-orange-400">
                <Flame class="h-4 w-4 fill-orange-400" />
                {game.streak} วัน
              </div>
              <div class="flex items-center gap-1 font-bold text-sky-400">
                <Gem class="h-4 w-4" />
                {game.gems} เพชร
              </div>
              <div class="flex items-center gap-1 font-bold text-cyan-300">
                <Shield class="h-4 w-4" />
                เกราะ {game.streakFreezes}
              </div>
            </div>
          </div>

          <div class="mt-3 flex items-center justify-between gap-2 border-t border-zinc-800 pt-3">
            <div>
              <div class="font-bold text-cyan-200">Streak Freeze 🧊</div>
              <div class="text-[11px] text-zinc-400">กันไฟสตรีคดับ 1 วันเมื่อติดธุระ</div>
            </div>
            <button
              type="button"
              disabled={game.gems < STREAK_FREEZE_COST_GEMS}
              onclick={handleBuyFreeze}
              class="flex shrink-0 items-center gap-1 rounded-xl bg-cyan-400 px-3 py-2 text-[11px] font-black text-zinc-950 disabled:opacity-40 active:scale-95"
            >
              <Sparkles class="h-3.5 w-3.5" />
              ซื้อ ({STREAK_FREEZE_COST_GEMS} 💎)
            </button>
          </div>
          {#if shopMsg}
            <p class="mt-2 text-[11px] font-semibold text-emerald-400">{shopMsg}</p>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}
