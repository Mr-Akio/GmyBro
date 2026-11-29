// Offline Web Audio API synthesis + Vibration + Screen Wake Lock

let audioCtx: AudioContext | null = null;
let globalSoundMuted = false;

export function setSoundMuted(muted: boolean): void {
  globalSoundMuted = muted;
}

function getAudioContext(): AudioContext | null {
  if (typeof window === 'undefined') return null;
  const Ctx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!Ctx) return null;
  if (!audioCtx) {
    audioCtx = new Ctx();
  }
  if (audioCtx.state === 'suspended') {
    void audioCtx.resume();
  }
  return audioCtx;
}

export function unlockAudio(): void {
  getAudioContext();
}

export function playTone(
  freq: number = 880,
  durationMs: number = 90,
  volume: number = 0.2,
  type: OscillatorType = 'sine'
): void {
  if (globalSoundMuted) return;
  const ctx = getAudioContext();
  if (!ctx) return;
  try {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(freq, ctx.currentTime);

    gain.gain.setValueAtTime(volume, ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + durationMs / 1000);

    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + durationMs / 1000);
  } catch {
    // Ignore audio errors on restricted devices
  }
}

export function playCheckPop(successPitch: boolean = true): void {
  playTone(successPitch ? 784 : 520, 75, 0.14, 'triangle');
  if (successPitch) {
    setTimeout(() => playTone(1046, 95, 0.14, 'sine'), 55);
  }
}

export function playTick(accent: boolean = false): void {
  playTone(accent ? 1046 : 660, accent ? 110 : 55, accent ? 0.22 : 0.12, 'triangle');
}

export function playTimerDone(): void {
  playTone(880, 120, 0.25, 'sine');
  setTimeout(() => playTone(1174, 180, 0.28, 'sine'), 140);
  setTimeout(() => playTone(1318, 250, 0.3, 'sine'), 320);
  vibrate([120, 80, 160]);
}

export function playQuestReward(): void {
  playTone(659, 90, 0.2, 'triangle');
  setTimeout(() => playTone(880, 110, 0.22, 'triangle'), 95);
  setTimeout(() => playTone(1318, 180, 0.24, 'sine'), 200);
  vibrate(35);
}

export function playCelebrationFanfare(): void {
  const notes = [523, 659, 784, 1046];
  notes.forEach((freq, idx) => {
    setTimeout(() => playTone(freq, idx === notes.length - 1 ? 320 : 110, 0.24, 'triangle'), idx * 110);
  });
  vibrate([60, 40, 60, 40, 140]);
}

export function vibrate(pattern: number | number[] = 40): void {
  if (typeof navigator !== 'undefined' && 'vibrate' in navigator) {
    try {
      navigator.vibrate(pattern);
    } catch {
      // Ignore on unsupported browsers (e.g. iOS Safari)
    }
  }
}

export class WakeLockController {
  private sentinel: WakeLockSentinel | null = null;

  async acquire(): Promise<boolean> {
    if (typeof navigator === 'undefined' || !('wakeLock' in navigator)) return false;
    try {
      this.sentinel = await navigator.wakeLock.request('screen');
      return true;
    } catch {
      return false;
    }
  }

  async release(): Promise<void> {
    if (this.sentinel) {
      try {
        await this.sentinel.release();
      } catch {
        // Ignore
      }
      this.sentinel = null;
    }
  }
}
