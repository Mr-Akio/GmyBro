<script lang="ts">
  import { slide } from 'svelte/transition';
  import { Calendar, Check, Dumbbell, Flame, Lock, Scale, TrendingUp, Trophy, Utensils } from 'lucide-svelte';
  import { playCheckPop } from '../lib/audio';
  import { calculateWeightPace } from '../lib/calculators';
  import { buildHeatmap, getSplitMeta } from '../lib/date';
  import { computeGameSummary, type PathNode } from '../lib/gamification';
  import { activeTab, appState } from '../lib/store';
  import type { HeatmapDay, WeightLog } from '../lib/types';
  import BroMascot from './BroMascot.svelte';

  const game = $derived(computeGameSummary($appState));

  const activeChecklistCount = $derived(
    $appState.checklist_items.filter((i) => i.active).length || 4
  );

  const heatmap = $derived(
    buildHeatmap($appState.workout_logs, $appState.nutrition_logs, activeChecklistCount, 112)
  );

  // Group 112 days (16 weeks) into 16 columns x 7 rows
  const weeks = $derived.by(() => {
    const cols: HeatmapDay[][] = [];
    for (let i = 0; i < heatmap.days.length; i += 7) {
      cols.push(heatmap.days.slice(i, i + 7));
    }
    return cols;
  });

  let selectedDay = $state<HeatmapDay | null>(null);
  let selectedNodeId = $state<string | null>(null);
  let selectedWeightPoint = $state<WeightLog | null>(null);

  const levelColor = (level: number) => {
    switch (level) {
      case 1:
        return 'bg-emerald-950 border-emerald-800/70';
      case 2:
        return 'bg-emerald-800 border-emerald-700';
      case 3:
        return 'bg-emerald-600 border-emerald-500';
      case 4:
        return 'bg-emerald-400 border-emerald-300 shadow-[0_0_8px_rgba(52,211,153,0.45)]';
      default:
        return 'bg-[#0b0c0e] border-white/[0.08]';
    }
  };

  // Weight Chart Geometry
  const weights = $derived($appState.weight_logs);
  const startW = $derived($appState.settings.start_weight);
  const targetMin = $derived($appState.settings.target_weight_min);
  const targetMax = $derived($appState.settings.target_weight_max);
  const currentW = $derived(weights[weights.length - 1]?.weight_kg ?? startW);
  const gainedW = $derived(Number((currentW - startW).toFixed(1)));
  const weightPace = $derived(calculateWeightPace(weights, $appState.settings));

  const chartModel = $derived.by(() => {
    const width = 320;
    const height = 156;
    const padL = 32;
    const padR = 14;
    const padT = 18;
    const padB = 24;

    const allVals = [...weights.map((w) => w.weight_kg), startW, targetMax];
    const minVal = Math.floor(Math.min(...allVals) - 1);
    const maxVal = Math.ceil(Math.max(...allVals) + 1);
    const span = Math.max(2, maxVal - minVal);

    const yFor = (kg: number) =>
      padT + ((maxVal - kg) / span) * (height - padT - padB);

    const pts = weights.map((w, idx) => {
      const x =
        weights.length <= 1
          ? (padL + width - padR) / 2
          : padL + (idx / (weights.length - 1)) * (width - padL - padR);
      return { x, y: yFor(w.weight_kg), ...w };
    });

    const polyline = pts.map((p) => `${p.x},${p.y}`).join(' ');
    const areaPath =
      pts.length > 1
        ? `M ${pts[0].x},${height - padB} L ${pts.map((p) => `${p.x},${p.y}`).join(' L ')} L ${pts[pts.length - 1].x},${height - padB} Z`
        : '';
    const targetYMin = yFor(targetMin);
    const targetYMax = yFor(targetMax);

    return {
      width,
      height,
      padL,
      padR,
      minVal,
      maxVal,
      yFor,
      pts,
      polyline,
      areaPath,
      targetYMin,
      targetYMax
    };
  });

  // Recent sessions grouped by date + split
  const recentSessions = $derived.by(() => {
    const grouped = new Map<string, { date: string; split: string; count: number }>();
    for (const log of $appState.workout_logs) {
      const key = `${log.workout_date}_${log.split_key}`;
      const existing = grouped.get(key);
      if (existing) {
        existing.count += 1;
      } else {
        grouped.set(key, {
          date: log.workout_date,
          split: log.split_key,
          count: 1
        });
      }
    }
    return Array.from(grouped.values())
      .sort((a, b) => b.date.localeCompare(a.date))
      .slice(0, 8);
  });

  const selectedNode = $derived(
    game.pathNodes.find((n) => n.id === selectedNodeId) ?? null
  );

  function ctaForNode(node: PathNode): { label: string; tab: 'workout' | 'bulk' } {
    if (node.icon === 'scale' || node.icon === 'utensils') {
      return { label: 'ไปแท็บสาย Bulk →', tab: 'bulk' };
    }
    return { label: 'ไปเล่นวันนี้ →', tab: 'workout' };
  }
</script>

<div class="space-y-4 pb-28">
  <!-- Summary KPI Row -->
  <div class="grid grid-cols-3 gap-2.5">
    <div class="gb-card p-3">
      <div class="flex items-center gap-1.5 text-[11px] font-medium text-zinc-400">
        <Flame class="h-3.5 w-3.5 text-orange-400" aria-hidden="true" />
        <span>สตรีคต่อเนื่อง</span>
      </div>
      <div class="mt-1 text-2xl font-black tabular-nums text-white">
        {heatmap.streak} <span class="text-xs font-normal text-zinc-400">วัน</span>
      </div>
    </div>

    <div class="gb-card p-3">
      <div class="flex items-center gap-1.5 text-[11px] font-medium text-zinc-400">
        <Trophy class="h-3.5 w-3.5 text-amber-400" aria-hidden="true" />
        <span>เล่นไปแล้ว</span>
      </div>
      <div class="mt-1 text-2xl font-black tabular-nums text-white">
        {heatmap.totalWorkouts} <span class="text-xs font-normal text-zinc-400">ครั้ง</span>
      </div>
    </div>

    <div class="gb-card p-3">
      <div class="flex items-center gap-1.5 text-[11px] font-medium text-zinc-400">
        <TrendingUp class="h-3.5 w-3.5 text-cyan-400" aria-hidden="true" />
        <span>น้ำหนักเพิ่ม</span>
      </div>
      <div class="mt-1 text-2xl font-black tabular-nums {gainedW >= 0 ? 'text-cyan-300' : 'text-rose-400'}">
        {gainedW >= 0 ? '+' : ''}{gainedW} <span class="text-xs font-normal text-zinc-400">กก.</span>
      </div>
    </div>
  </div>

  <!-- Duolingo-Style Interactive Bulk Journey Node Path -->
  <section class="gb-card p-4">
    <div class="flex items-center justify-between gap-2">
      <div>
        <h2 class="text-base font-bold text-white">เส้นทางปั้นหุ่น (Bulk Path)</h2>
        <p class="text-xs tabular-nums text-zinc-400">
          Lv.{game.level} {game.rankTitle} · {game.totalXp} XP · แตะแต่ละด่านได้
        </p>
      </div>
      <span class="rounded-xl border border-emerald-500/30 bg-emerald-500/15 px-2.5 py-1 text-xs font-bold tabular-nums text-emerald-300">
        {game.pathNodes.filter((n) => n.status === 'done').length}/{game.pathNodes.length} ด่าน
      </span>
    </div>

    <div class="relative mt-5 flex flex-col items-center space-y-3">
      <div class="pointer-events-none absolute top-6 bottom-6 left-1/2 w-0.5 -translate-x-1/2 bg-white/[0.08]" aria-hidden="true"></div>
      {#each game.pathNodes as node, idx (node.id)}
        {@const offsetClass =
          idx % 4 === 1
            ? 'translate-x-5'
            : idx % 4 === 3
              ? '-translate-x-5'
              : ''}
        {@const isExpanded = selectedNodeId === node.id}
        <div class="relative z-10 flex w-full flex-col items-center">
          <button
            type="button"
            onclick={() => {
              playCheckPop(node.status !== 'locked');
              selectedNodeId = isExpanded ? null : node.id;
            }}
            aria-expanded={isExpanded}
            class="flex items-center gap-3 rounded-2xl px-2 py-1 text-left transition active:scale-95 {offsetClass}"
          >
            <div
              class="flex h-14 w-14 shrink-0 items-center justify-center rounded-full border-4 shadow-lg transition {node.status ===
              'done'
                ? 'border-emerald-300 bg-emerald-500 text-zinc-950'
                : node.status === 'current'
                  ? 'border-amber-300 bg-amber-400 text-zinc-950 shadow-amber-400/25'
                  : 'border-zinc-700 bg-[#1c1e24] text-zinc-400'} {isExpanded ? 'ring-4 ring-white/15' : ''}"
            >
              {#if node.status === 'done'}
                <Check class="h-6 w-6 stroke-[3]" aria-hidden="true" />
              {:else if node.status === 'locked'}
                <Lock class="h-5 w-5" aria-hidden="true" />
              {:else if node.icon === 'flame'}
                <Flame class="h-6 w-6" aria-hidden="true" />
              {:else if node.icon === 'scale'}
                <Scale class="h-6 w-6" aria-hidden="true" />
              {:else if node.icon === 'utensils'}
                <Utensils class="h-6 w-6" aria-hidden="true" />
              {:else if node.icon === 'trophy'}
                <Trophy class="h-6 w-6" aria-hidden="true" />
              {:else}
                <Dumbbell class="h-6 w-6" aria-hidden="true" />
              {/if}
            </div>

            <div class="w-[160px] rounded-xl border px-2.5 py-2 transition {isExpanded
              ? 'border-emerald-400/50 bg-[#16181e]'
              : 'border-white/[0.06] bg-[#0b0c0e]/95'}">
              <div
                class="text-xs font-bold {node.status === 'locked'
                  ? 'text-zinc-300'
                  : node.status === 'current'
                    ? 'text-amber-300'
                    : 'text-emerald-300'}"
              >
                {node.title}
              </div>
              <div class="text-[11px] text-zinc-400">{node.subtitle}</div>
            </div>

            {#if node.status === 'current'}
              <BroMascot mood={game.mascotMood} size={40} />
            {/if}
          </button>

          {#if isExpanded && selectedNode}
            {@const cta = ctaForNode(selectedNode)}
            <div
              transition:slide={{ duration: 150 }}
              class="gb-inset mt-2 flex w-full items-center justify-between gap-2 border-emerald-500/35 px-3 py-2.5 text-xs"
            >
              <div>
                <div class="font-bold text-white">
                  {selectedNode.status === 'done'
                    ? 'ปลดล็อกสำเร็จแล้ว!'
                    : selectedNode.status === 'current'
                      ? 'ด่านเป้าหมายปัจจุบันของคุณ'
                      : 'ด่านถัดไปในเส้นทาง'}
                </div>
                <div class="text-[11px] text-zinc-400">{selectedNode.subtitle}</div>
              </div>
              {#if selectedNode.status !== 'done'}
                <button
                  type="button"
                  onclick={() => activeTab.set(cta.tab)}
                  class="shrink-0 rounded-xl bg-emerald-500 px-3 py-2 text-[11px] font-extrabold text-zinc-950 active:scale-95"
                >
                  {cta.label}
                </button>
              {/if}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  </section>

  <!-- GitHub-style Workout + Bulk Heatmap -->
  <section class="gb-card p-4">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <Calendar class="h-4 w-4 text-emerald-400" aria-hidden="true" />
        <h2 class="text-base font-bold text-white">ตารางวินัย 16 สัปดาห์</h2>
      </div>
      <div class="flex items-center gap-1 text-[11px] text-zinc-400">
        <span>น้อย</span>
        {#each [0, 1, 2, 3, 4] as lvl}
          <span class="h-3 w-3 rounded-[3px] border {levelColor(lvl)}"></span>
        {/each}
        <span>ครบ</span>
      </div>
    </div>

    <div class="mt-3 overflow-x-auto pb-1">
      <div class="inline-flex gap-1.5">
        {#each weeks as col, cIdx (cIdx)}
          <div class="flex flex-col gap-1.5">
            {#each col as day (day.date)}
              <button
                type="button"
                onclick={() => {
                  playCheckPop(day.level > 0);
                  selectedDay = day;
                }}
                class="h-4 w-4 rounded-[4px] border transition hover:scale-110 {levelColor(day.level)} {selectedDay?.date === day.date ? 'ring-2 ring-cyan-300' : ''}"
                title={`${day.date}: เล่น ${day.workout_count} ท่า, กิน ${day.nutrition_checked}/${day.nutrition_total}`}
                aria-label={`${day.date} level ${day.level}`}
              ></button>
            {/each}
          </div>
        {/each}
      </div>
    </div>

    {#if selectedDay}
      <div class="gb-inset mt-3 flex items-center justify-between gap-2 px-3 py-2 text-xs">
        <span class="font-semibold tabular-nums text-zinc-100">{selectedDay.date}</span>
        <span class="tabular-nums text-zinc-300">
          เล่น <strong class="text-emerald-400">{selectedDay.workout_count}</strong> ท่า ·
          กิน <strong class="text-emerald-400">{selectedDay.nutrition_checked}/{selectedDay.nutrition_total}</strong> ·
          เกนเนอร์ <strong class="text-cyan-300">{selectedDay.gainer_scoops}</strong> สกู๊ป
        </span>
      </div>
    {:else}
      <p class="mt-2 text-xs text-zinc-400">
        แตะช่องสีเขียวเพื่อดูรายละเอียดแต่ละวัน (เขียวเข้ม = เล่นครบ + กินถึง)
      </p>
    {/if}
  </section>

  <!-- Body Weight Line Chart (interactive data points) -->
  <section class="gb-card p-4">
    <div class="flex items-center justify-between gap-2">
      <div>
        <h2 class="text-base font-bold text-white">กราฟน้ำหนักสาย Bulk</h2>
        <p class="text-xs tabular-nums text-zinc-400">
          ปัจจุบัน <strong class="text-cyan-300">{currentW.toFixed(1)} กก.</strong> ·
          เป้า {targetMin}–{targetMax} กก.
        </p>
      </div>
      {#if weightPace.weeklyRateKg !== null}
        <div class="gb-inset px-2.5 py-1.5 text-right text-xs">
          <div class="text-[11px] text-zinc-400">อัตราเฉลี่ย</div>
          <div class="font-bold tabular-nums {weightPace.weeklyRateKg >= 0 ? 'text-emerald-400' : 'text-rose-400'}">
            {weightPace.weeklyRateKg >= 0 ? '+' : ''}{weightPace.weeklyRateKg} กก./สัปดาห์
          </div>
        </div>
      {/if}
    </div>

    <!-- Pace & ETA Summary -->
    <div
      class="mt-3 rounded-xl border px-3 py-2.5 text-xs {weightPace.isStagnant
        ? 'border-amber-500/40 bg-amber-500/10 text-amber-200'
        : 'border-white/[0.06] bg-[#0b0c0e] text-zinc-300'}"
    >
      {#if weightPace.weeksToMinTarget !== null}
        <div class="font-semibold tabular-nums text-cyan-300">
          คาดว่าจะถึง {targetMin} กก. ในอีก ~{weightPace.weeksToMinTarget} สัปดาห์
          {#if weightPace.weeksToMaxTarget !== null}
            (ถึง {targetMax} กก. ~{weightPace.weeksToMaxTarget} สัปดาห์)
          {/if}
        </div>
      {/if}
      <p class="mt-0.5 text-xs leading-relaxed opacity-90">{weightPace.advice}</p>
    </div>

    {#if weights.length === 0}
      <div class="mt-4 rounded-xl border border-dashed border-white/10 p-6 text-center text-xs text-zinc-400">
        ยังไม่มีข้อมูลน้ำหนัก
        <button
          type="button"
          onclick={() => activeTab.set('bulk')}
          class="ml-1 font-bold text-cyan-300 underline"
        >
          ไปบันทึกครั้งแรกเลย →
        </button>
      </div>
    {:else}
      <div class="mt-3">
        <svg viewBox={`0 0 ${chartModel.width} ${chartModel.height}`} class="w-full overflow-visible">
          <defs>
            <linearGradient id="weightAreaGrad" x1="0" x2="0" y1="0" y2="1">
              <stop offset="0%" stop-color="#22d3ee" stop-opacity="0.28" />
              <stop offset="100%" stop-color="#22d3ee" stop-opacity="0" />
            </linearGradient>
          </defs>

          <!-- Target Zone Band -->
          <rect
            x={chartModel.padL}
            y={chartModel.targetYMax}
            width={chartModel.width - chartModel.padL - chartModel.padR}
            height={Math.max(4, chartModel.targetYMin - chartModel.targetYMax)}
            fill="#10b981"
            fill-opacity="0.12"
            rx="4"
          />
          <line
            x1={chartModel.padL}
            y1={chartModel.targetYMin}
            x2={chartModel.width - chartModel.padR}
            y2={chartModel.targetYMin}
            stroke="#10b981"
            stroke-opacity="0.45"
            stroke-dasharray="4 3"
          />
          <text x={chartModel.padL + 4} y={chartModel.targetYMax + 10} fill="#34d399" font-size="9">
            เป้า {targetMin}-{targetMax} kg
          </text>

          <!-- Y Axis Labels -->
          <text x="2" y={chartModel.yFor(chartModel.maxVal) + 4} fill="#a1a1aa" font-size="9">
            {chartModel.maxVal}
          </text>
          <text x="2" y={chartModel.yFor(chartModel.minVal) + 4} fill="#a1a1aa" font-size="9">
            {chartModel.minVal}
          </text>

          <!-- Gradient Fill + Weight Polyline -->
          {#if chartModel.areaPath}
            <path d={chartModel.areaPath} fill="url(#weightAreaGrad)" />
          {/if}
          {#if chartModel.pts.length > 1}
            <polyline
              fill="none"
              stroke="#22d3ee"
              stroke-width="2.5"
              stroke-linecap="round"
              stroke-linejoin="round"
              points={chartModel.polyline}
            />
          {/if}

          <!-- Clickable Data Points -->
          {#each chartModel.pts as pt (pt.id)}
            {@const isSel = selectedWeightPoint?.id === pt.id}
            <g
              role="button"
              tabindex="0"
              aria-label={`วันที่ ${pt.log_date} น้ำหนัก ${pt.weight_kg} กก.`}
              onclick={() => {
                playCheckPop(true);
                selectedWeightPoint = isSel ? null : pt;
              }}
              onkeydown={(e) => {
                if (e.key === 'Enter' || e.key === ' ') {
                  selectedWeightPoint = isSel ? null : pt;
                }
              }}
              class="cursor-pointer"
            >
              <circle cx={pt.x} cy={pt.y} r="13" fill="transparent" />
              <circle
                cx={pt.x}
                cy={pt.y}
                r={isSel ? 5.5 : 4}
                fill={isSel ? '#22d3ee' : '#070709'}
                stroke="#22d3ee"
                stroke-width="2.5"
              />
              <text x={pt.x} y={pt.y - 8} text-anchor="middle" fill="#e4e4e7" font-size="9" font-weight="bold">
                {pt.weight_kg}
              </text>
            </g>
          {/each}
        </svg>

        {#if selectedWeightPoint}
          <div class="gb-inset mt-2 flex items-center justify-between gap-2 px-3 py-2 text-xs">
            <span class="font-semibold tabular-nums text-cyan-300">
              {selectedWeightPoint.log_date} · {selectedWeightPoint.weight_kg.toFixed(1)} กก.
            </span>
            <span class="truncate text-zinc-400">
              {selectedWeightPoint.note || 'ไม่มีโน้ต'}
            </span>
          </div>
        {/if}
      </div>
    {/if}
  </section>

  <!-- Recent Workout History -->
  <section class="gb-card p-4">
    <h2 class="text-base font-bold text-white">ประวัติการเล่นล่าสุด</h2>
    {#if recentSessions.length === 0}
      <p class="mt-2 text-xs text-zinc-400">ยังไม่มีประวัติการเล่น เริ่มติ๊กเซตแรกในแท็บ "เล่นวันนี้" ได้เลย</p>
    {:else}
      <div class="mt-3 space-y-2">
        {#each recentSessions as s (`${s.date}_${s.split}`)}
          {@const meta = getSplitMeta(s.split, $appState.settings.program_splits)}
          <div class="gb-inset flex items-center justify-between px-3 py-2.5 text-xs">
            <div>
              <span class="font-bold text-white">{meta.title}</span>
              <span class="ml-2 tabular-nums text-zinc-400">{s.date}</span>
            </div>
            <span class="rounded-lg bg-emerald-500/15 px-2.5 py-0.5 font-semibold tabular-nums text-emerald-300">
              {s.count} ท่า
            </span>
          </div>
        {/each}
      </div>
    {/if}
  </section>
</div>
