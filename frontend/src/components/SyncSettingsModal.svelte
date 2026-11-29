<script lang="ts">
  import { Cloud, Download, KeyRound, RefreshCw, Sparkles, Trash2, Upload, X } from 'lucide-svelte';
  import { unlockWithPin } from '../lib/api';
  import {
    appState,
    importStateJson,
    loadDemoShowcaseData,
    resetAllLocalData,
    runSync,
    syncStatus,
    updateSyncConfig
  } from '../lib/store';

  interface Props {
    open: boolean;
    onclose: () => void;
  }

  let { open, onclose }: Props = $props();

  let apiUrl = $state($appState.sync.apiBaseUrl);
  let localGeminiKey = $state($appState.sync.localGeminiKey ?? '');
  let pin = $state('');
  let unlocking = $state(false);
  let feedback = $state('');

  $effect(() => {
    if (open) {
      apiUrl = $appState.sync.apiBaseUrl;
      localGeminiKey = $appState.sync.localGeminiKey ?? '';
      feedback = '';
    }
  });

  function saveLocalGeminiKey() {
    updateSyncConfig(apiUrl, $appState.sync.token, localGeminiKey);
    feedback = localGeminiKey.trim()
      ? 'บันทึก Gemini API Key ลงเครื่องเรียบร้อย (ไม่ถูกส่งขึ้น Git)'
      : 'ล้าง Gemini API Key ในเครื่องแล้ว';
  }

  async function handleUnlockAndSync() {
    if (!apiUrl.trim() || !pin.trim()) {
      feedback = 'กรุณาใส่ Rust API URL และ PIN';
      return;
    }
    unlocking = true;
    feedback = 'กำลังปลดล็อก (หาก Render พักอยู่ อาจรอตื่น ~30-50 วิ)...';
    try {
      const token = await unlockWithPin(apiUrl, pin);
      updateSyncConfig(apiUrl, token);
      pin = '';
      const ok = await runSync(false);
      feedback = ok ? 'เชื่อมต่อและซิงก์ข้อมูลเรียบร้อย!' : $syncStatus.message;
    } catch (err) {
      feedback = err instanceof Error ? err.message : 'เชื่อมต่อไม่สำเร็จ';
    } finally {
      unlocking = false;
    }
  }

  function exportJson() {
    const blob = new Blob([JSON.stringify($appState, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `gmybro-backup-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  function handleImport(e: Event) {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        importStateJson(String(reader.result ?? ''));
        feedback = 'นำเข้าข้อมูลเรียบร้อย!';
      } catch (err) {
        feedback = err instanceof Error ? err.message : 'นำเข้าไฟล์ไม่สำเร็จ';
      }
    };
    reader.readAsText(file);
  }
</script>

{#if open}
  <div
    role="dialog"
    aria-modal="true"
    aria-label="ซิงก์ Cloud และสำรองข้อมูล"
    class="fixed inset-0 z-50 flex items-end justify-center bg-black/75 p-3 backdrop-blur-sm sm:items-center"
  >
    <div class="gb-card w-full max-w-md p-4 shadow-2xl">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <Cloud class="h-5 w-5 text-emerald-400" aria-hidden="true" />
          <h2 class="text-base font-bold text-white">ซิงก์ Cloud (Rust API) & ข้อมูล</h2>
        </div>
        <button
          type="button"
          onclick={onclose}
          aria-label="ปิดหน้าต่างซิงก์"
          class="flex h-10 w-10 items-center justify-center rounded-xl bg-[#1c1e24] text-zinc-300 hover:text-white"
        >
          <X class="h-5 w-5" aria-hidden="true" />
        </button>
      </div>

      <div class="mt-4 space-y-3 text-xs">
        <label class="block space-y-1">
          <span class="text-zinc-400">Rust API URL (เช่น https://gmybro-api.onrender.com)</span>
          <input
            type="url"
            bind:value={apiUrl}
            placeholder="http://localhost:8080"
            class="w-full rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2.5 text-sm text-white placeholder:text-zinc-600"
          />
        </label>

        <div class="flex gap-2">
          <div class="relative flex-1">
            <KeyRound class="absolute top-3 left-3 h-4 w-4 text-zinc-500" />
            <input
              type="password"
              inputmode="numeric"
              bind:value={pin}
              placeholder={$appState.sync.token ? 'เชื่อมต่อแล้ว (ใส่ PIN เพื่อรีเฟรช)' : 'ใส่ PIN (ค่าเริ่มต้น 1234)'}
              class="w-full rounded-xl border border-zinc-700 bg-zinc-950 py-2.5 pr-3 pl-9 text-sm text-white placeholder:text-zinc-600"
            />
          </div>
          <button
            type="button"
            disabled={unlocking}
            onclick={handleUnlockAndSync}
            class="rounded-xl bg-emerald-500 px-4 py-2.5 font-bold text-zinc-950 disabled:opacity-50"
          >
            {unlocking ? 'กำลังเชื่อม...' : 'ปลดล็อก'}
          </button>
        </div>

        {#if $appState.sync.token}
          <div class="flex items-center justify-between rounded-xl bg-zinc-950/70 px-3 py-2">
            <div>
              <span class="font-semibold text-emerald-400">Token พร้อมใช้งาน</span>
              {#if $appState.sync.lastSyncedAt}
                <span class="ml-1 text-zinc-500">
                  · ซิงก์ล่าสุด {new Date($appState.sync.lastSyncedAt).toLocaleTimeString('th-TH')}
                </span>
              {/if}
            </div>
            <button
              type="button"
              onclick={() => runSync(false)}
              class="flex items-center gap-1 rounded-lg bg-zinc-800 px-2.5 py-1.5 font-semibold text-zinc-200"
            >
              <RefreshCw class="h-3.5 w-3.5" />
              ซิงก์เลย
            </button>
          </div>
        {/if}

        {#if feedback || $syncStatus.message}
          <p class="rounded-xl bg-zinc-950 p-2.5 text-zinc-300">
            {feedback || $syncStatus.message}
          </p>
        {/if}

        <div class="border-t border-zinc-800 pt-3 space-y-1.5">
          <label for="local-gemini-key" class="block font-semibold text-zinc-400">
            Gemini API Key (เก็บเฉพาะใน Browser เครื่องนี้ สำหรับใช้ AI ตอนยังไม่ต่อ Rust API)
          </label>
          <div class="flex gap-2">
            <input
              id="local-gemini-key"
              type="password"
              bind:value={localGeminiKey}
              placeholder="AIza..."
              class="flex-1 rounded-xl border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-white placeholder:text-zinc-600"
            />
            <button
              type="button"
              onclick={saveLocalGeminiKey}
              class="rounded-xl bg-zinc-800 px-3 py-2 font-semibold text-emerald-400"
            >
              บันทึก
            </button>
          </div>
        </div>

        <div class="border-t border-zinc-800 pt-3 space-y-2">
          <div class="font-semibold text-zinc-400">สำหรับโชว์พอร์ต & สำรองข้อมูลในเครื่อง</div>
          <div class="grid grid-cols-2 gap-2">
            <button
              type="button"
              onclick={() => {
                loadDemoShowcaseData();
                feedback = 'โหลดข้อมูลตัวอย่าง 14 วันเรียบร้อย!';
              }}
              class="flex items-center justify-center gap-1.5 rounded-xl bg-amber-500/15 px-3 py-2.5 font-semibold text-amber-300"
            >
              <Sparkles class="h-4 w-4" />
              โหลด Demo 14 วัน
            </button>

            <button
              type="button"
              onclick={() => {
                resetAllLocalData();
                feedback = 'ล้างประวัติเหลือเฉพาะตารางตั้งต้นแล้ว';
              }}
              class="flex items-center justify-center gap-1.5 rounded-xl bg-rose-500/15 px-3 py-2.5 font-semibold text-rose-300"
            >
              <Trash2 class="h-4 w-4" />
              ล้างข้อมูลประวัติ
            </button>

            <button
              type="button"
              onclick={exportJson}
              class="flex items-center justify-center gap-1.5 rounded-xl bg-zinc-800 px-3 py-2.5 font-semibold text-zinc-200"
            >
              <Download class="h-4 w-4" />
              Export JSON
            </button>

            <label class="flex cursor-pointer items-center justify-center gap-1.5 rounded-xl bg-zinc-800 px-3 py-2.5 font-semibold text-zinc-200">
              <Upload class="h-4 w-4" />
              Import JSON
              <input type="file" accept="application/json" onchange={handleImport} class="hidden" />
            </label>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}
