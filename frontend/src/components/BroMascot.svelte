<script lang="ts">
  interface Props {
    mood?: 'idle' | 'cheering' | 'celebrating';
    size?: number;
  }

  let { mood = 'idle', size = 56 }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 96 96"
  fill="none"
  class="shrink-0 {mood === 'celebrating' ? 'animate-bounce' : ''}"
  aria-label="Gym Bro Mascot"
>
  <!-- Dumbbell Ears / Side Plates -->
  <rect x="6" y="32" width="12" height="32" rx="6" fill="#059669" />
  <rect x="78" y="32" width="12" height="32" rx="6" fill="#059669" />
  <rect x="14" y="42" width="10" height="12" rx="3" fill="#34d399" />
  <rect x="72" y="42" width="10" height="12" rx="3" fill="#34d399" />

  <!-- BroBot Body -->
  <rect x="20" y="18" width="56" height="60" rx="22" fill="#10b981" />
  <rect x="25" y="23" width="46" height="50" rx="18" fill="#059669" fill-opacity="0.28" />

  <!-- Headband -->
  <rect x="20" y="25" width="56" height="9" rx="4" fill="#fbbf24" />

  <!-- Eyes -->
  {#if mood === 'celebrating'}
    <path d="M33 47c2-4 7-4 9 0" stroke="#09090b" stroke-width="3.5" stroke-linecap="round" />
    <path d="M54 47c2-4 7-4 9 0" stroke="#09090b" stroke-width="3.5" stroke-linecap="round" />
  {:else if mood === 'cheering'}
    <circle cx="38" cy="46" r="5" fill="#09090b" />
    <circle cx="58" cy="46" r="5" fill="#09090b" />
    <circle cx="39.5" cy="44.5" r="1.8" fill="#ffffff" />
    <circle cx="59.5" cy="44.5" r="1.8" fill="#ffffff" />
  {:else}
    <circle cx="38" cy="46" r="4.5" fill="#09090b" />
    <circle cx="58" cy="46" r="4.5" fill="#09090b" />
    <circle cx="39" cy="45" r="1.4" fill="#ffffff" />
    <circle cx="59" cy="45" r="1.4" fill="#ffffff" />
  {/if}

  <!-- Cheeks -->
  <circle cx="30" cy="54" r="3.5" fill="#fb7185" fill-opacity="0.55" />
  <circle cx="66" cy="54" r="3.5" fill="#fb7185" fill-opacity="0.55" />

  <!-- Mouth -->
  {#if mood === 'celebrating'}
    <path d="M40 57c3 7 13 7 16 0Z" fill="#09090b" />
  {:else if mood === 'cheering'}
    <path d="M41 57c3 5 11 5 14 0" stroke="#09090b" stroke-width="3.2" stroke-linecap="round" />
  {:else}
    <path d="M43 58h10" stroke="#09090b" stroke-width="3" stroke-linecap="round" />
  {/if}

  <!-- Flame Spark on Head when cheering/celebrating -->
  {#if mood !== 'idle'}
    <path d="M48 4c3 4 5 7 5 10a5 5 0 1 1-10 0c0-3 2-6 5-10Z" fill="#f97316" />
    <circle cx="48" cy="14" r="2.2" fill="#fde047" />
  {/if}
</svg>
