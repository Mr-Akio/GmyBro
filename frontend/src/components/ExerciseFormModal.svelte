<script lang="ts">
  import { AlertTriangle, CheckCircle2, ExternalLink, Film, PlayCircle, X } from 'lucide-svelte';
  import { buildYoutubeSearchUrl, getFormGuide, toYoutubeEmbedUrl } from '../lib/formGuide';
  import type { Exercise } from '../lib/types';

  interface Props {
    exercise: Exercise | null;
    onclose: () => void;
  }

  let { exercise, onclose }: Props = $props();

  const guide = $derived(exercise ? getFormGuide(exercise) : null);
  const embedUrl = $derived(exercise ? toYoutubeEmbedUrl(exercise.video_url) : null);
  const youtubeUrl = $derived(exercise ? buildYoutubeSearchUrl(exercise, false) : '#');
  const shortsUrl = $derived(exercise ? buildYoutubeSearchUrl(exercise, true) : '#');
</script>

{#if exercise && guide}
  <div
    role="dialog"
    aria-modal="true"
    aria-label={`คู่มือและคลิปสอนท่า ${exercise.name_en}`}
    class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-2 backdrop-blur-sm sm:items-center"
  >
    <div class="gb-card flex max-h-[88dvh] w-full max-w-md flex-col shadow-2xl">
      <!-- Header -->
      <div class="flex items-start justify-between gap-2 border-b border-white/[0.08] p-4">
        <div>
          <div class="text-[11px] font-semibold text-emerald-400">
            คู่มือ & คลิปสอนฟอร์ม · {exercise.muscle_group}
          </div>
          <h2 class="mt-0.5 text-base font-bold text-white">
            {exercise.name_en} <span class="text-sm font-normal text-zinc-400">({exercise.name_th})</span>
          </h2>
          <p class="mt-0.5 text-xs text-cyan-300">
            ระดับปัจจุบัน: {exercise.tiers[exercise.current_tier_index] ?? exercise.name_en}
          </p>
        </div>
        <button
          type="button"
          onclick={onclose}
          aria-label="ปิดหน้าต่างคู่มือท่า"
          class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-300 hover:text-white"
        >
          <X class="h-5 w-5" aria-hidden="true" />
        </button>
      </div>

      <!-- Body -->
      <div class="flex-1 space-y-3 overflow-y-auto p-4 text-xs">
        {#if embedUrl}
          <div class="aspect-video overflow-hidden rounded-xl border border-white/10 bg-black">
            <iframe
              src={embedUrl}
              title={exercise.name_en}
              class="h-full w-full"
              allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
              allowfullscreen
            ></iframe>
          </div>
        {/if}

        <!-- Direct Video Clip Buttons -->
        <div class="grid grid-cols-2 gap-2">
          <a
            href={youtubeUrl}
            target="_blank"
            rel="noopener noreferrer"
            class="flex min-h-[44px] items-center justify-center gap-1.5 rounded-xl border border-rose-500/40 bg-rose-500/20 px-3 py-2.5 text-xs font-bold text-rose-100 active:scale-95"
          >
            <PlayCircle class="h-4 w-4 text-rose-400" aria-hidden="true" />
            <span>คลิปสอน (YouTube)</span>
            <ExternalLink class="h-3 w-3 opacity-75" aria-hidden="true" />
          </a>

          <a
            href={shortsUrl}
            target="_blank"
            rel="noopener noreferrer"
            class="gb-btn-secondary flex items-center justify-center gap-1.5 px-3 text-xs"
          >
            <Film class="h-4 w-4 text-cyan-400" aria-hidden="true" />
            <span>คลิปสั้น Shorts</span>
            <ExternalLink class="h-3 w-3 opacity-75" aria-hidden="true" />
          </a>
        </div>

        {#if exercise.video_url && !embedUrl}
          <a
            href={exercise.video_url}
            target="_blank"
            rel="noopener noreferrer"
            class="flex min-h-[44px] items-center justify-center gap-1.5 rounded-xl border border-cyan-500/40 bg-cyan-500/15 px-3 py-2.5 font-bold text-cyan-200"
          >
            <span>เปิดคลิปที่คุณบันทึกไว้</span>
            <ExternalLink class="h-3.5 w-3.5" aria-hidden="true" />
          </a>
        {/if}

        <!-- Offline Form Checklist -->
        <div class="gb-inset p-3.5">
          <div class="flex items-center gap-1.5 font-bold text-emerald-400">
            <CheckCircle2 class="h-4 w-4" aria-hidden="true" />
            <span>จุดโฟกัสคุมฟอร์ม (ดูแบบออฟไลน์ได้)</span>
          </div>
          <ul class="mt-2 space-y-1.5 leading-relaxed text-zinc-200">
            {#each guide.cues as cue, idx}
              <li class="flex gap-2">
                <span class="font-bold text-emerald-400">{idx + 1}.</span>
                <span>{cue}</span>
              </li>
            {/each}
          </ul>
        </div>

        <!-- Common Mistake -->
        <div class="rounded-xl border border-amber-500/35 bg-amber-500/10 p-3.5 text-amber-100">
          <div class="flex items-center gap-1.5 font-bold text-amber-300">
            <AlertTriangle class="h-4 w-4" aria-hidden="true" />
            <span>ข้อควรระวัง (กันบาดเจ็บ)</span>
          </div>
          <p class="mt-1 leading-relaxed">{guide.mistake}</p>
        </div>

        {#if exercise.notes}
          <div class="gb-inset px-3 py-2.5 text-xs text-zinc-300">
            <strong class="text-white">โน้ตท่านี้:</strong> {exercise.notes}
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
