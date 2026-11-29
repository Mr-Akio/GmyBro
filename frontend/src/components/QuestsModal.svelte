<script lang="ts">
  import { Check, Flame, Gem, Gift, Shield, Snowflake, Sparkles, X } from 'lucide-svelte';
  import { playQuestReward } from '../lib/audio';
  import { computeGameSummary, STREAK_FREEZE_COST_GEMS } from '../lib/gamification';
  import {
    appState,
    buyStreakFreeze,
    claimDailyQuest,
    showToast,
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
    showToast('รับรางวัลภารกิจแล้ว!', 'success');
  }

  function handleBuyFreeze() {
    if (buyStreakFreeze(game.gems)) {
      playQuestReward();
      shopMsg = 'ซื้อ Streak Freeze +1 เรียบร้อย!';
      showToast(shopMsg, 'success');
    } else {
      shopMsg = `เพชรยังไม่พอ (ต้องใช้ ${STREAK_FREEZE_COST_GEMS} เพชร)`;
      showToast(shopMsg, 'warning');
    }
    setTimeout(() => (shopMsg = ''), 2500);
  }

  function handleProtectYesterday() {
    useStreakFreezeOnDate(game.yesterdayDate);
    playQuestReward();
    shopMsg = 'ใช้ Streak Freeze ปกป้องสตรีคเมื่อวานแล้ว!';
    showToast(shopMsg, 'success');
    setTimeout(() => (shopMsg = ''), 2500);
  }
</script>

{#if open}
  <div
    role="dialog"
    aria-modal="true"
    aria-label="ภารกิจประจำวันและ Streak Freeze"
    class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-2 backdrop-blur-sm sm:items-center"
  >
    <div class="gb-card flex max-h-[88dvh] w-full max-w-md flex-col shadow-2xl">
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-white/[0.08] p-4">
        <div class="flex items-center gap-3">
          <BroMascot mood={game.mascotMood} size={44} />
          <div>
            <div class="flex items-center gap-1.5">
              <span class="text-sm font-black text-white">Lv.{game.level} {game.rankTitle}</span>
              <span class="rounded-md bg-emerald-500/15 px-1.5 py-0.5 text-[11px] font-bold tabular-nums text-emerald-300">
                {game.totalXp} XP
              </span>
            </div>
            <p class="mt-0.5 text-[11px] text-zinc-400">{game.mascotMessage}</p>
          </div>
        </div>
        <button
          type="button"
          onclick={onclose}
          aria-label="ปิดหน้าต่างภารกิจ"
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-300 hover:text-white"
        >
          <X class="h-5 w-5" aria-hidden="true" />
        </button>
      </div>

      <div class="flex-1 space-y-4 overflow-y-auto p-4 text-xs">
        <!-- Level XP Bar -->
        <div class="gb-inset p-3.5">
          <div class="flex items-center justify-between text-[11px]">
            <span class="font-semibold text-zinc-300">ความคืบหน้าสู่ Lv.{game.level + 1}</span>
            <span class="font-mono tabular-nums text-emerald-400">{game.xpInLevel} / {game.xpForNextLevel} XP</span>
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
              <Snowflake class="h-5 w-5 shrink-0 text-cyan-300" aria-hidden="true" />
              <div>
                <div class="font-bold text-cyan-200">เมื่อวาน ({game.yesterdayDate}) พลาดไปนิดเดียว!</div>
                <div class="text-[11px] text-cyan-300/80">ใช้ Streak Freeze เพื่อไม่ให้ไฟสตรีคดับได้</div>
              </div>
            </div>
            <button
              type="button"
              onclick={handleProtectYesterday}
              class="min-h-[40px] shrink-0 rounded-xl bg-cyan-400 px-3.5 py-2 text-xs font-black text-zinc-950 active:scale-95"
            >
              ใช้เกราะ
            </button>
          </div>
        {/if}

        <!-- Daily Quests (3 Quests) -->
        <div>
          <div class="mb-2.5 flex items-center justify-between">
            <span class="flex items-center gap-1.5 font-bold text-white">
              <Gift class="h-4 w-4 text-amber-400" aria-hidden="true" />
              <span>ภารกิจประจำวัน ({game.questsCompletedCount}/3)</span>
            </span>
            <span class="text-[11px] text-zinc-400">รีเซ็ตทุกเที่ยงคืน</span>
          </div>

          <div class="space-y-2.5">
            {#each game.dailyQuests as q (q.id)}
              {@const pct = Math.min(100, Math.round((q.progress / q.target) * 100))}
              <div
                class="rounded-xl border p-3.5 {q.claimed
                  ? 'border-emerald-500/35 bg-emerald-950/25'
                  : q.completed
                    ? 'border-amber-400/50 bg-amber-500/10'
                    : 'border-white/[0.06] bg-[#0b0c0e]'}"
              >
                <div class="flex items-center justify-between gap-2">
                  <div class="font-semibold text-white">{q.title}</div>
                  {#if q.claimed}
                    <span class="flex items-center gap-1 rounded-lg bg-emerald-500/20 px-2.5 py-1 text-[11px] font-bold text-emerald-300">
                      <Check class="h-3 w-3 stroke-[3]" aria-hidden="true" />
                      รับแล้ว
                    </span>
                  {:else if q.completed}
                    <button
                      type="button"
                      onclick={() => handleClaim(q.claimKey)}
                      class="flex min-h-[36px] shrink-0 items-center gap-1 rounded-xl bg-amber-400 px-3 py-1.5 text-[11px] font-black text-zinc-950 active:scale-95"
                    >
                      <span>+{q.xpReward} XP</span>
                      <span>·</span>
                      <span class="flex items-center gap-0.5">+{q.gemReward} <Gem class="h-3 w-3" aria-hidden="true" /></span>
                    </button>
                  {:else}
                    <span class="shrink-0 text-xs font-bold tabular-nums text-zinc-400">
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
        <div class="gb-inset p-3.5">
          <div class="flex items-center gap-4">
            <div class="flex items-center gap-1 font-bold tabular-nums text-orange-400">
              <Flame class="h-4 w-4 fill-orange-400" aria-hidden="true" />
              <span>{game.streak} วัน</span>
            </div>
            <div class="flex items-center gap-1 font-bold tabular-nums text-sky-400">
              <Gem class="h-4 w-4" aria-hidden="true" />
              <span>{game.gems} เพชร</span>
            </div>
            <div class="flex items-center gap-1 font-bold tabular-nums text-cyan-300">
              <Shield class="h-4 w-4" aria-hidden="true" />
              <span>เกราะ {game.streakFreezes}</span>
            </div>
          </div>

          <div class="mt-3 flex items-center justify-between gap-2 border-t border-white/[0.08] pt-3">
            <div>
              <div class="flex items-center gap-1.5 font-bold text-cyan-200">
                <Snowflake class="h-3.5 w-3.5 text-cyan-300" aria-hidden="true" />
                <span>Streak Freeze</span>
              </div>
              <div class="text-[11px] text-zinc-400">กันไฟสตรีคดับ 1 วันเมื่อติดธุระ</div>
            </div>
            <button
              type="button"
              disabled={game.gems < STREAK_FREEZE_COST_GEMS}
              onclick={handleBuyFreeze}
              class="flex min-h-[40px] shrink-0 items-center gap-1.5 rounded-xl bg-cyan-400 px-3.5 py-2 text-xs font-black text-zinc-950 disabled:opacity-40 active:scale-95"
            >
              <Sparkles class="h-3.5 w-3.5" aria-hidden="true" />
              <span>ซื้อ {STREAK_FREEZE_COST_GEMS}</span>
              <Gem class="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
          {#if shopMsg}
            <p class="mt-2 text-xs font-semibold text-emerald-400">{shopMsg}</p>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}
