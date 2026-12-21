<script setup lang="ts">
import { computed } from 'vue'
import { Flame, Pause, Play } from '@lucide/vue'

const props = defineProps<{
  holderName: string
  roundNumber: number
  totalRounds: number | null
  secondsLeft: number
  totalSeconds: number
  secretFuse: boolean
  running: boolean
  ticking: boolean
}>()

const emit = defineEmits<{
  toggleTimer: []
}>()

const RADIUS = 78
const CIRCUMFERENCE = 2 * Math.PI * RADIUS

const progress = computed(() => {
  if (!props.ticking) return 1
  if (props.secretFuse) return 1
  if (props.totalSeconds <= 0) return 0
  return Math.max(0, Math.min(1, props.secondsLeft / props.totalSeconds))
})

const dashOffset = computed(() => CIRCUMFERENCE * (1 - progress.value))

const isUrgent = computed(
  () => props.ticking && !props.secretFuse && props.secondsLeft <= 10,
)

const strokeColor = computed(() => {
  if (!props.ticking) return '#64748b'
  if (props.secretFuse) return '#f59e0b'
  if (props.secondsLeft <= 10) return '#fb7185'
  if (props.secondsLeft <= 25) return '#fbbf24'
  return '#34d399'
})

const formattedTime = computed(() => {
  if (props.secretFuse) return '??:??'
  const shown = props.ticking ? props.secondsLeft : props.totalSeconds
  const mins = Math.floor(shown / 60)
  const secs = shown % 60
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
})
</script>

<template>
  <div
    class="flex w-full max-w-xs shrink-0 flex-col items-center gap-4 rounded-3xl border border-white/15 bg-slate-900/80 p-5 text-center shadow-2xl backdrop-blur-md"
  >
    <div class="flex w-full items-center justify-between text-xs font-bold">
      <span
        class="inline-flex items-center gap-1 rounded-full bg-rose-500/20 px-3 py-1 uppercase tracking-wider text-rose-300"
      >
        <Flame class="size-3.5" />
        Ronde {{ roundNumber
        }}{{ totalRounds !== null ? ` / ${totalRounds}` : '' }}
      </span>
      <button
        v-if="ticking"
        type="button"
        data-testid="bomb-pause-btn"
        class="inline-flex items-center gap-1 rounded-full border border-white/15 bg-slate-800 px-3 py-1 text-slate-200 transition hover:bg-slate-700"
        @click="emit('toggleTimer')"
      >
        <Pause
          v-if="running"
          class="size-3.5"
        />
        <Play
          v-else
          class="size-3.5"
        />
        {{ running ? 'Jeda' : 'Lanjut' }}
      </button>
    </div>

    <div
      class="relative flex size-48 items-center justify-center"
      :class="
        isUrgent
          ? 'bomb-shake'
          : ticking && (secretFuse || secondsLeft <= 20)
            ? 'bomb-wobble'
            : ticking
              ? 'float-slow'
              : ''
      "
    >
      <svg
        viewBox="0 0 180 180"
        class="absolute inset-0 size-full -rotate-90"
        aria-hidden="true"
      >
        <circle
          cx="90"
          cy="90"
          :r="RADIUS"
          fill="none"
          stroke="rgba(255,255,255,0.12)"
          stroke-width="10"
        />
        <circle
          cx="90"
          cy="90"
          :r="RADIUS"
          fill="none"
          :stroke="strokeColor"
          stroke-width="10"
          stroke-linecap="round"
          :stroke-dasharray="CIRCUMFERENCE"
          :stroke-dashoffset="dashOffset"
          class="ring-glide"
        />
      </svg>

      <div
        class="relative overflow-hidden rounded-full border-2 border-white/15 shadow-2xl"
      >
        <img
          src="/game-art/surprise-bomb.webp"
          alt="Bom waktu aktif"
          class="size-32 object-cover"
        />
      </div>
    </div>

    <div
      class="font-game text-4xl font-bold tracking-wider tabular-nums"
      :class="
        isUrgent
          ? 'text-rose-400'
          : secretFuse && ticking
            ? 'text-amber-300'
            : 'text-white'
      "
      data-testid="bomb-timer-text"
    >
      {{ formattedTime }}
    </div>

    <div
      :key="holderName"
      class="score-pop w-full rounded-2xl border border-amber-400/40 bg-amber-500/15 px-4 py-2.5"
    >
      <p class="text-[11px] font-bold uppercase tracking-widest text-amber-200">
        Bom Sedang Dipegang
      </p>
      <p class="font-game text-2xl font-bold text-white">
        {{ holderName }}
      </p>
    </div>
  </div>
</template>
