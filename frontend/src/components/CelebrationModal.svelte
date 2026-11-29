<script lang="ts">
  import { Check, Flame, Sparkles, Trophy } from 'lucide-svelte';
  import { quickDrinkGainerToday, showToast } from '../lib/store';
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
    showToast('บันทึกชงเกนเนอร์หลังเล่นแล้ว! (+2 สกู๊ป)', 'success');
    setTimeout(() => {
      gainerMarked = false;
      onclose();
    }, 850);
  }
</script>

{#if open}
  <div
    role="dialog"
    aria-modal="true"
    aria-label="สรุปการฝึกวันนี้"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4 backdrop-blur-sm"
  >
    <div class="gb-card w-full max-w-sm border-emerald-500/45 p-6 text-center shadow-2xl">
      <div class="flex justify-center">
        <BroMascot mood="celebrating" size={92} />
      </div>

      <div class="mt-2 inline-flex items-center gap-1.5 rounded-full bg-emerald-500/20 px-3 py-1 text-xs font-bold text-emerald-300">
        <Trophy class="h-3.5 w-3.5" aria-hidden="true" />
        <span>จบตาราง {splitTitle} แล้ว!</span>
      </div>

      <h2 class="mt-3 text-2xl font-black tracking-tight text-white">โหดมาก Bro!</h2>
      <p class="mt-1 text-xs leading-relaxed text-zinc-300">
        ไฟสตรีคต่อเนื่องทำงานแล้ว อย่าลืมเติมสารอาหารหลังเล่นทันทีนะ
      </p>

      <div class="mt-4 grid grid-cols-2 gap-2.5">
        <div class="rounded-2xl border border-orange-500/30 bg-orange-500/10 p-3">
          <div class="flex items-center justify-center gap-1 text-xs font-semibold text-orange-300">
            <Flame class="h-4 w-4 fill-orange-400 text-orange-400" aria-hidden="true" />
            <span>สตรีค</span>
          </div>
          <div class="mt-1 text-2xl font-black tabular-nums text-white">{streak} วัน</div>
        </div>

        <div class="rounded-2xl border border-emerald-500/30 bg-emerald-500/10 p-3">
          <div class="flex items-center justify-center gap-1 text-xs font-semibold text-emerald-300">
            <Sparkles class="h-4 w-4" aria-hidden="true" />
            <span>Lv.{level}</span>
          </div>
          <div class="mt-1 text-sm font-black text-white">{rankTitle}</div>
          <div class="text-[11px] tabular-nums text-zinc-400">{totalXp} XP</div>
        </div>
      </div>

      <div class="mt-5 space-y-2.5">
        <button
          type="button"
          onclick={handleDrinkGainer}
          class="flex min-h-[48px] w-full items-center justify-center gap-2 rounded-2xl bg-cyan-400 py-3 text-sm font-black text-zinc-950 transition hover:bg-cyan-300 active:scale-95"
        >
          <Check class="h-4 w-4 stroke-[3]" aria-hidden="true" />
          <span>{gainerMarked ? 'บันทึกเกนเนอร์เรียบร้อย!' : 'ชงเกนเนอร์หลังเล่นแล้ว'}</span>
        </button>

        <button
          type="button"
          onclick={onclose}
          class="gb-btn-secondary w-full text-xs"
        >
          ลุยต่อ / ปิดหน้าต่าง
        </button>
      </div>
    </div>
  </div>
{/if}
