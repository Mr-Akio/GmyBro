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
  <div class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-2 backdrop-blur-sm sm:items-center">
    <div class="flex max-h-[88dvh] w-full max-w-md flex-col rounded-2xl border border-zinc-800 bg-zinc-900 shadow-2xl">
      <!-- Header -->
      <div class="flex items-start justify-between gap-2 border-b border-zinc-800 p-4">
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
          class="rounded-xl bg-zinc-800 p-1.5 text-zinc-400 hover:text-white"
        >
          <X class="h-5 w-5" />
        </button>
      </div>

      <!-- Body -->
      <div class="flex-1 space-y-3 overflow-y-auto p-4 text-xs">
        {#if embedUrl}
          <div class="overflow-hidden rounded-xl border border-zinc-800 bg-black aspect-video">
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
            class="flex items-center justify-center gap-1.5 rounded-xl bg-rose-500/20 border border-rose-500/40 px-3 py-3 text-xs font-bold text-rose-200 active:scale-95"
          >
            <PlayCircle class="h-4 w-4 text-rose-400" />
            ดูคลิปสอน (YouTube)
            <ExternalLink class="h-3 w-3 opacity-75" />
          </a>

          <a
            href={shortsUrl}
            target="_blank"
            rel="noopener noreferrer"
            class="flex items-center justify-center gap-1.5 rounded-xl bg-zinc-800 border border-zinc-700 px-3 py-3 text-xs font-bold text-zinc-200 active:scale-95"
          >
            <Film class="h-4 w-4 text-cyan-400" />
            คลิปสั้น 15 วิ (Shorts)
            <ExternalLink class="h-3 w-3 opacity-75" />
          </a>
        </div>

        {#if exercise.video_url && !embedUrl}
          <a
            href={exercise.video_url}
            target="_blank"
            rel="noopener noreferrer"
            class="flex items-center justify-center gap-1.5 rounded-xl border border-cyan-500/40 bg-cyan-500/15 px-3 py-2.5 font-bold text-cyan-200"
          >
            เปิดคลิปที่คุณบันทึกไว้
            <ExternalLink class="h-3.5 w-3.5" />
          </a>
        {/if}

        <!-- Offline Form Checklist -->
        <div class="rounded-xl border border-zinc-800 bg-zinc-950/70 p-3">
          <div class="flex items-center gap-1.5 font-bold text-emerald-400">
            <CheckCircle2 class="h-4 w-4" />
            จุดโฟกัสคุมฟอร์ม (ดูแบบออฟไลน์ได้)
          </div>
          <ul class="mt-2 space-y-1.5 text-zinc-200 leading-relaxed">
            {#each guide.cues as cue, idx}
              <li class="flex gap-2">
                <span class="font-bold text-emerald-400">{idx + 1}.</span>
                <span>{cue}</span>
              </li>
            {/each}
          </ul>
        </div>

        <!-- Common Mistake -->
        <div class="rounded-xl border border-amber-500/30 bg-amber-500/10 p-3 text-amber-200">
          <div class="flex items-center gap-1.5 font-bold text-amber-300">
            <AlertTriangle class="h-4 w-4" />
            ข้อควรระวัง (กันบาดเจ็บ)
          </div>
          <p class="mt-1 leading-relaxed">{guide.mistake}</p>
        </div>

        {#if exercise.notes}
          <div class="rounded-xl bg-zinc-950 px-3 py-2 text-[11px] text-zinc-400">
            <strong class="text-zinc-300">โน้ตท่านี้:</strong> {exercise.notes}
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
