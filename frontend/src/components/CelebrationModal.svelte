<script lang="ts">
  import { Check, Flame, Sparkles, Trophy } from 'lucide-svelte';
  import { quickDrinkGainerToday } from '../lib/store';
  import BroMascot from './BroMascot.svelte';

  interface Props {
    open: boolean;
    streak: number;
    level: number;
    rankTitle: string;
    totalXp: number;
    splitTitle: string;
    onclose: () => void;
  }

  let { open, streak, level, rankTitle, totalXp, splitTitle, onclose }: Props = $props();

  let gainerMarked = $state(false);

  function handleDrinkGainer() {
    quickDrinkGainerToday();
    gainerMarked = true;
    setTimeout(() => {
      gainerMarked = false;
      onclose();
    }, 900);
  }
</script>

{#if open}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4 backdrop-blur-sm">
    <div class="w-full max-w-sm rounded-3xl border border-emerald-500/50 bg-zinc-900 p-6 text-center shadow-2xl">
      <div class="flex justify-center">
        <BroMascot mood="celebrating" size={92} />
      </div>

      <div class="mt-2 inline-flex items-center gap-1.5 rounded-full bg-emerald-500/20 px-3 py-1 text-xs font-bold text-emerald-300">
        <Trophy class="h-3.5 w-3.5" />
        จบตาราง {splitTitle} แล้ว!
      </div>

      <h2 class="mt-3 text-2xl font-black tracking-tight text-white">โหดมาก Bro!</h2>
      <p class="mt-1 text-xs text-zinc-400">
        ไฟสตรีคต่อเนื่องทำงานแล้ว อย่าลืมเติมสารอาหารหลังเล่นทันทีนะ
      </p>

      <div class="mt-4 grid grid-cols-2 gap-2.5">
        <div class="rounded-2xl border border-orange-500/30 bg-orange-500/10 p-3">
          <div class="flex items-center justify-center gap-1 text-xs font-semibold text-orange-300">
            <Flame class="h-4 w-4 fill-orange-400 text-orange-400" />
            สตรีค
          </div>
          <div class="mt-1 text-2xl font-black text-white">{streak} วัน</div>
        </div>

        <div class="rounded-2xl border border-emerald-500/30 bg-emerald-500/10 p-3">
          <div class="flex items-center justify-center gap-1 text-xs font-semibold text-emerald-300">
            <Sparkles class="h-4 w-4" />
            Lv.{level}
          </div>
          <div class="mt-1 text-sm font-black text-white">{rankTitle}</div>
          <div class="text-[10px] text-zinc-400">{totalXp} XP</div>
        </div>
      </div>

      <div class="mt-5 space-y-2">
        <button
          type="button"
          onclick={handleDrinkGainer}
          class="flex w-full items-center justify-center gap-2 rounded-2xl bg-cyan-400 py-3.5 text-sm font-black text-zinc-950 active:scale-95"
        >
          <Check class="h-4 w-4 stroke-[3]" />
          {gainerMarked ? 'บันทึกเกนเนอร์เรียบร้อย!' : '✓ ชงเกนเนอร์หลังเล่นแล้ว'}
        </button>

        <button
          type="button"
          onclick={onclose}
          class="w-full rounded-2xl bg-zinc-800 py-3 text-xs font-bold text-zinc-300 active:scale-95"
        >
          ลุยต่อ / ปิดหน้าต่าง
        </button>
      </div>
    </div>
  </div>
{/if}
