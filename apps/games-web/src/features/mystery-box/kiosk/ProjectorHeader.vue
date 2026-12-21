<script setup lang="ts">
import { computed } from 'vue'
import {
  Flag,
  Gamepad2,
  Maximize2,
  Minimize2,
  Sparkles,
  Undo2,
  Volume2,
  VolumeX,
} from '@lucide/vue'
import { useMotionPreference } from '@/shared/motion/useMotionPreference'

const motion = useMotionPreference()

const props = defineProps<{
  gameName?: string
  unitLabel?: string
  packTitle: string
  remainingBoxes: number
  totalBoxes: number
  canUndo: boolean
  muted: boolean
  isFullscreen: boolean
}>()

const emit = defineEmits<{
  undo: []
  toggleMute: []
  toggleFullscreen: []
  endGame: []
}>()

const openedBoxes = computed(() =>
  Math.max(0, props.totalBoxes - props.remainingBoxes),
)

const progressPercent = computed(() =>
  props.totalBoxes > 0
    ? Math.round((openedBoxes.value / props.totalBoxes) * 100)
    : 0,
)
</script>

<template>
  <header
    class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-white/10 bg-slate-950/75 px-4 py-3 text-white backdrop-blur-md"
  >
    <div class="flex min-w-0 items-center gap-3">
      <div
        class="flex shrink-0 items-center gap-1.5 rounded-xl bg-gradient-to-br from-indigo-500 to-violet-600 px-3 py-1.5 shadow-lg shadow-indigo-950/60"
      >
        <Gamepad2 class="size-4 text-amber-300" />
        <span class="font-game text-sm font-bold tracking-wide">
          241 GAMES
        </span>
      </div>

      <div class="min-w-0">
        <h1
          class="font-game truncate text-lg font-bold leading-tight sm:text-xl"
        >
          {{ gameName ?? 'Kotak Bernomor' }} · {{ packTitle }}
        </h1>
        <div class="mt-1 flex items-center gap-2">
          <div class="h-2 w-28 overflow-hidden rounded-full bg-slate-800">
            <div
              class="h-full rounded-full bg-gradient-to-r from-sky-400 via-indigo-400 to-amber-400 transition-all duration-300"
              :style="{ width: `${progressPercent}%` }"
            />
          </div>
          <p class="text-xs font-medium text-slate-300 tabular-nums">
            Sisa {{ remainingBoxes }} dari {{ totalBoxes }}
            {{ unitLabel ?? 'kotak' }}
          </p>
        </div>
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <button
        type="button"
        data-testid="undo-btn"
        :disabled="!canUndo"
        class="inline-flex items-center gap-1.5 rounded-xl border border-white/15 bg-slate-900/90 px-3.5 py-2 text-sm font-semibold text-white transition hover:border-white/30 hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-35"
        @click="emit('undo')"
      >
        <Undo2 class="size-4 text-amber-300" />
        Undo
      </button>

      <button
        type="button"
        data-testid="motion-btn"
        class="inline-flex items-center gap-1.5 rounded-xl border border-white/15 bg-slate-900/90 px-3.5 py-2 text-sm font-semibold text-white transition hover:border-white/30 hover:bg-slate-800"
        @click="motion.toggleMotion()"
      >
        <Sparkles
          class="size-4"
          :class="motion.enabled.value ? 'text-amber-300' : 'text-slate-500'"
        />
        {{ motion.enabled.value ? 'Animasi' : 'Statis' }}
      </button>

      <button
        type="button"
        data-testid="mute-btn"
        class="inline-flex items-center gap-1.5 rounded-xl border border-white/15 bg-slate-900/90 px-3.5 py-2 text-sm font-semibold text-white transition hover:border-white/30 hover:bg-slate-800"
        @click="emit('toggleMute')"
      >
        <VolumeX
          v-if="muted"
          class="size-4 text-rose-400"
        />
        <Volume2
          v-else
          class="size-4 text-emerald-400"
        />
        {{ muted ? 'Bisukan' : 'Suara' }}
      </button>

      <button
        type="button"
        data-testid="fullscreen-btn"
        class="inline-flex items-center gap-1.5 rounded-xl border border-white/15 bg-slate-900/90 px-3.5 py-2 text-sm font-semibold text-white transition hover:border-white/30 hover:bg-slate-800"
        @click="emit('toggleFullscreen')"
      >
        <Minimize2
          v-if="isFullscreen"
          class="size-4 text-sky-300"
        />
        <Maximize2
          v-else
          class="size-4 text-sky-300"
        />
        {{ isFullscreen ? 'Keluar' : 'Layar Penuh' }}
      </button>

      <button
        type="button"
        data-testid="end-game-btn"
        class="arcade-btn inline-flex items-center gap-1.5 rounded-xl bg-gradient-to-b from-rose-500 to-rose-600 px-3.5 py-2 text-sm font-bold text-white"
        @click="emit('endGame')"
      >
        <Flag class="size-4" />
        Akhiri Sesi
      </button>
    </div>
  </header>
</template>
