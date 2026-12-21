const MUTE_STORAGE_KEY = 'mts241-games-muted'

export type SoundEffect =
  | 'open'
  | 'correct'
  | 'wrong'
  | 'bonus'
  | 'bomb'
  | 'swap'
  | 'tick'
  | 'timeout'
  | 'finish'

export interface SoundEngine {
  isMuted(): boolean
  setMuted(muted: boolean): void
  toggleMute(): boolean
  play(effect: SoundEffect): void
}

interface ToneStep {
  frequency: number
  duration: number
  delay: number
  type: OscillatorType
  gain: number
}

const SOUND_PATTERNS: Record<SoundEffect, readonly ToneStep[]> = {
  open: [
    { frequency: 440, duration: 0.08, delay: 0, type: 'sine', gain: 0.14 },
    { frequency: 660, duration: 0.1, delay: 0.06, type: 'sine', gain: 0.14 },
  ],
  correct: [
    { frequency: 523, duration: 0.1, delay: 0, type: 'triangle', gain: 0.18 },
    {
      frequency: 659,
      duration: 0.1,
      delay: 0.08,
      type: 'triangle',
      gain: 0.18,
    },
    {
      frequency: 784,
      duration: 0.18,
      delay: 0.16,
      type: 'triangle',
      gain: 0.2,
    },
  ],
  wrong: [
    { frequency: 240, duration: 0.14, delay: 0, type: 'sawtooth', gain: 0.12 },
    {
      frequency: 180,
      duration: 0.22,
      delay: 0.12,
      type: 'sawtooth',
      gain: 0.12,
    },
  ],
  bonus: [
    { frequency: 587, duration: 0.08, delay: 0, type: 'triangle', gain: 0.18 },
    {
      frequency: 784,
      duration: 0.08,
      delay: 0.07,
      type: 'triangle',
      gain: 0.18,
    },
    {
      frequency: 1046,
      duration: 0.2,
      delay: 0.14,
      type: 'triangle',
      gain: 0.2,
    },
  ],
  bomb: [
    { frequency: 190, duration: 0.12, delay: 0, type: 'sawtooth', gain: 0.16 },
    {
      frequency: 120,
      duration: 0.24,
      delay: 0.1,
      type: 'sawtooth',
      gain: 0.16,
    },
  ],
  swap: [
    { frequency: 392, duration: 0.09, delay: 0, type: 'sine', gain: 0.15 },
    { frequency: 587, duration: 0.09, delay: 0.08, type: 'sine', gain: 0.15 },
    { frequency: 440, duration: 0.12, delay: 0.16, type: 'sine', gain: 0.15 },
  ],
  tick: [{ frequency: 880, duration: 0.04, delay: 0, type: 'sine', gain: 0.1 }],
  timeout: [
    { frequency: 494, duration: 0.16, delay: 0, type: 'sine', gain: 0.16 },
    { frequency: 392, duration: 0.26, delay: 0.18, type: 'sine', gain: 0.16 },
  ],
  finish: [
    { frequency: 523, duration: 0.1, delay: 0, type: 'triangle', gain: 0.18 },
    {
      frequency: 659,
      duration: 0.1,
      delay: 0.09,
      type: 'triangle',
      gain: 0.18,
    },
    {
      frequency: 784,
      duration: 0.1,
      delay: 0.18,
      type: 'triangle',
      gain: 0.18,
    },
    {
      frequency: 1046,
      duration: 0.28,
      delay: 0.27,
      type: 'triangle',
      gain: 0.22,
    },
  ],
}

function readMutedFlag(storage?: Storage): boolean {
  try {
    return storage?.getItem(MUTE_STORAGE_KEY) === 'true'
  } catch {
    return false
  }
}

function writeMutedFlag(muted: boolean, storage?: Storage): void {
  try {
    storage?.setItem(MUTE_STORAGE_KEY, muted ? 'true' : 'false')
  } catch {
    return
  }
}

function resolveLocalStorage(storage?: Storage): Storage | undefined {
  if (storage) return storage
  if (typeof window === 'undefined') return undefined
  try {
    return window.localStorage
  } catch {
    return undefined
  }
}

export function createSoundEngine(storage?: Storage): SoundEngine {
  const targetStorage = resolveLocalStorage(storage)
  let muted = readMutedFlag(targetStorage)
  let audioCtx: AudioContext | null = null

  function ensureContext(): AudioContext | null {
    if (audioCtx) return audioCtx
    if (typeof AudioContext === 'undefined') return null
    try {
      audioCtx = new AudioContext()
      return audioCtx
    } catch {
      return null
    }
  }

  return {
    isMuted() {
      return muted
    },
    setMuted(next) {
      muted = next
      writeMutedFlag(next, targetStorage)
    },
    toggleMute() {
      muted = !muted
      writeMutedFlag(muted, targetStorage)
      return muted
    },
    play(effect) {
      if (muted) return
      const ctx = ensureContext()
      if (!ctx) return
      try {
        if (ctx.state === 'suspended') {
          void ctx.resume().catch(() => undefined)
        }
        const now = ctx.currentTime
        for (const step of SOUND_PATTERNS[effect]) {
          const osc = ctx.createOscillator()
          const gainNode = ctx.createGain()
          osc.type = step.type
          osc.frequency.setValueAtTime(step.frequency, now + step.delay)
          gainNode.gain.setValueAtTime(step.gain, now + step.delay)
          gainNode.gain.exponentialRampToValueAtTime(
            0.001,
            now + step.delay + step.duration,
          )
          osc.connect(gainNode)
          gainNode.connect(ctx.destination)
          osc.start(now + step.delay)
          osc.stop(now + step.delay + step.duration + 0.01)
        }
      } catch {
        return
      }
    },
  }
}
