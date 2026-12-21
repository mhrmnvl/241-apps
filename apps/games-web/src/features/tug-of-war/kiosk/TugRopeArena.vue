<script setup lang="ts">
import { computed } from 'vue'
import { ArrowLeft, ArrowRight, Crown, Flag } from '@lucide/vue'
import type { TugMode, TugSide } from '../domain/types'

const props = defineProps<{
  leftTeamName: string
  rightTeamName: string
  ropePosition: number
  targetPulls: number
  mode: TugMode
  activeSide: TugSide
}>()

const emit = defineEmits<{
  nudge: [delta: number]
}>()

const knotPercent = computed(() => {
  const ratio = props.ropePosition / Math.max(1, props.targetPulls)
  return 50 + ratio * 42
})

const notches = computed(() =>
  Array.from(
    { length: props.targetPulls * 2 + 1 },
    (_, i) => i - props.targetPulls,
  ),
)

const statusText = computed(() => {
  if (props.ropePosition < 0)
    return `${props.leftTeamName} unggul ${Math.abs(props.ropePosition)} tarikan`
  if (props.ropePosition > 0)
    return `${props.rightTeamName} unggul ${props.ropePosition} tarikan`
  return 'Posisi Seimbang'
})
</script>

<template>
  <section class="shrink-0 px-4 py-3">
    <div
      class="rounded-3xl border border-white/15 bg-slate-900/75 p-4 shadow-2xl backdrop-blur-md"
    >
      <div class="mb-3 flex items-center justify-between gap-3">
        <div
          class="flex items-center gap-2 rounded-2xl border px-4 py-2 transition"
          :class="
            mode === 'TURN' && activeSide === 'LEFT'
              ? 'border-sky-300 bg-sky-500/25 ring-2 ring-sky-400/50'
              : 'border-sky-400/35 bg-sky-950/60'
          "
        >
          <Crown
            v-if="mode === 'TURN' && activeSide === 'LEFT'"
            class="size-4 text-amber-300"
          />
          <span class="font-game text-xl font-bold text-sky-200">
            {{ leftTeamName }}
          </span>
          <button
            type="button"
            aria-label="Geser tali ke kiri"
            class="rounded-lg border border-sky-300/30 bg-slate-950/60 p-1 text-sky-200 hover:bg-sky-900/70"
            @click="emit('nudge', -1)"
          >
            <ArrowLeft class="size-4" />
          </button>
        </div>

        <span
          :key="ropePosition"
          data-testid="tug-status-label"
          class="score-pop font-game rounded-full border border-amber-400/40 bg-amber-500/15 px-4 py-1 text-sm font-bold text-amber-200 sm:text-base"
        >
          {{ statusText }}
        </span>

        <div
          class="flex items-center gap-2 rounded-2xl border px-4 py-2 transition"
          :class="
            mode === 'TURN' && activeSide === 'RIGHT'
              ? 'border-rose-300 bg-rose-500/25 ring-2 ring-rose-400/50'
              : 'border-rose-400/35 bg-rose-950/60'
          "
        >
          <button
            type="button"
            aria-label="Geser tali ke kanan"
            class="rounded-lg border border-rose-300/30 bg-slate-950/60 p-1 text-rose-200 hover:bg-rose-900/70"
            @click="emit('nudge', 1)"
          >
            <ArrowRight class="size-4" />
          </button>
          <span class="font-game text-xl font-bold text-rose-200">
            {{ rightTeamName }}
          </span>
          <Crown
            v-if="mode === 'TURN' && activeSide === 'RIGHT'"
            class="size-4 text-amber-300"
          />
        </div>
      </div>

      <div
        class="relative flex h-16 items-center overflow-hidden rounded-2xl border border-white/10 bg-slate-950/85"
      >
        <div
          class="absolute inset-y-0 left-0 w-[12%] border-r-2 border-dashed border-sky-400/70 bg-sky-500/20"
        />
        <div
          class="absolute inset-y-0 right-0 w-[12%] border-l-2 border-dashed border-rose-400/70 bg-rose-500/20"
        />
        <div
          class="absolute inset-y-0 left-1/2 w-0.5 -translate-x-1/2 bg-white/30"
        />

        <div
          class="pointer-events-none absolute inset-x-[8%] flex items-center justify-between"
        >
          <span
            v-for="tick in notches"
            :key="tick"
            class="size-2 rounded-full"
            :class="tick === 0 ? 'bg-amber-300' : 'bg-white/25'"
          />
        </div>

        <div
          class="h-3 w-full bg-gradient-to-r from-amber-600 via-amber-400 to-amber-600 opacity-90 shadow-inner"
        />

        <div
          data-testid="tug-knot-flag"
          class="tug-glide absolute top-1/2 flex size-12 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-2xl border-2 border-amber-200 bg-gradient-to-b from-rose-500 to-red-700 text-white shadow-xl"
          :style="{ left: `${knotPercent}%` }"
        >
          <Flag class="size-6" />
        </div>
      </div>
    </div>
  </section>
</template>
