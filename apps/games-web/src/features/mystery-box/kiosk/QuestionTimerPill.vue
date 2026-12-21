<script setup lang="ts">
import { computed } from 'vue'
import { AlarmClock, Pause, Play, RotateCcw } from '@lucide/vue'

const RADIUS = 18
const CIRCUMFERENCE = 2 * Math.PI * RADIUS

const props = defineProps<{
  secondsLeft: number
  totalSeconds?: number
  running: boolean
  expired: boolean
}>()

const emit = defineEmits<{
  toggle: []
  reset: []
}>()

const formattedTimer = computed(() => {
  const mins = Math.floor(props.secondsLeft / 60)
  const secs = props.secondsLeft % 60
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
})

const progressRatio = computed(() => {
  const denom = Math.max(1, props.totalSeconds ?? props.secondsLeft)
  return Math.max(0, Math.min(1, props.secondsLeft / denom))
})

const dashOffset = computed(() => CIRCUMFERENCE * (1 - progressRatio.value))

const isUrgent = computed(
  () => !props.expired && props.secondsLeft > 0 && props.secondsLeft <= 5,
)

const ringStrokeClass = computed(() => {
  if (props.expired || isUrgent.value) return 'stroke-rose-400'
  if (progressRatio.value <= 0.5) return 'stroke-amber-400'
  return 'stroke-emerald-400'
})
</script>

<template>
  <div
    data-testid="timer-pill"
    class="flex items-center gap-3 rounded-2xl border-2 px-3.5 py-1.5 shadow-lg transition-colors"
    :class="
      expired
        ? 'border-rose-400 bg-rose-950/90 text-rose-100'
        : isUrgent
          ? 'timer-urgent border-rose-400/80 bg-rose-950/80 text-rose-100'
          : progressRatio <= 0.5
            ? 'border-amber-400/70 bg-amber-950/75 text-amber-100'
            : 'border-emerald-400/60 bg-slate-800/90 text-white'
    "
  >
    <div class="relative flex size-11 shrink-0 items-center justify-center">
      <svg
        v-if="!expired"
        class="size-11 -rotate-90"
        viewBox="0 0 44 44"
        aria-hidden="true"
      >
        <circle
          cx="22"
          cy="22"
          :r="RADIUS"
          fill="none"
          stroke-width="4"
          class="stroke-white/15"
        />
        <circle
          cx="22"
          cy="22"
          :r="RADIUS"
          fill="none"
          stroke-width="4"
          stroke-linecap="round"
          class="ring-glide"
          :class="ringStrokeClass"
          :stroke-dasharray="CIRCUMFERENCE"
          :stroke-dashoffset="dashOffset"
        />
      </svg>
      <AlarmClock
        class="absolute size-4"
        :class="expired || isUrgent ? 'text-rose-300' : 'text-white/90'"
      />
    </div>

    <span class="font-game text-2xl font-bold tracking-wide tabular-nums">
      {{ expired ? 'Waktu Habis' : formattedTimer }}
    </span>

    <div class="flex items-center gap-1">
      <button
        v-if="!expired"
        type="button"
        class="rounded-xl bg-white/10 p-2 text-white transition hover:bg-white/20"
        aria-label="Jeda atau lanjut timer"
        @click="emit('toggle')"
      >
        <Pause
          v-if="running"
          class="size-4"
        />
        <Play
          v-else
          class="size-4"
        />
      </button>
      <button
        type="button"
        class="rounded-xl bg-white/10 p-2 text-white transition hover:bg-white/20"
        aria-label="Ulang timer"
        @click="emit('reset')"
      >
        <RotateCcw class="size-4" />
      </button>
    </div>
  </div>
</template>
