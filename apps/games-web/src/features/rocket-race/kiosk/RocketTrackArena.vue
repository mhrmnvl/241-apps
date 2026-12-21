<script setup lang="ts">
import { Crown, Flag, Flame, Rocket } from '@lucide/vue'
import type { RocketMode, RocketTeam } from '../domain/types'

const props = defineProps<{
  teams: RocketTeam[]
  activeTeamIndex: number
  targetSteps: number
  mode: RocketMode
  turboStreak: boolean
}>()

const emit = defineEmits<{
  selectTeam: [teamId: string]
  nudgeStep: [payload: { teamId: string; delta: number }]
}>()

interface LaneTheme {
  rail: string
  fill: string
  rocket: string
  activeRing: string
}

const DEFAULT_LANE: LaneTheme = {
  rail: 'border-sky-400/35 bg-sky-950/40',
  fill: 'from-sky-500/80 to-cyan-400',
  rocket:
    'bg-gradient-to-br from-sky-400 to-blue-600 text-white shadow-sky-500/50',
  activeRing: 'border-sky-300 ring-2 ring-sky-400/60',
}

const LANE_THEMES: readonly LaneTheme[] = [
  DEFAULT_LANE,
  {
    rail: 'border-emerald-400/35 bg-emerald-950/40',
    fill: 'from-emerald-500/80 to-teal-400',
    rocket:
      'bg-gradient-to-br from-emerald-400 to-teal-600 text-white shadow-emerald-500/50',
    activeRing: 'border-emerald-300 ring-2 ring-emerald-400/60',
  },
  {
    rail: 'border-amber-400/35 bg-amber-950/40',
    fill: 'from-amber-400/85 to-orange-500',
    rocket:
      'bg-gradient-to-br from-amber-300 to-orange-500 text-slate-950 shadow-amber-500/50',
    activeRing: 'border-amber-300 ring-2 ring-amber-400/60',
  },
  {
    rail: 'border-violet-400/35 bg-violet-950/40',
    fill: 'from-violet-500/80 to-fuchsia-500',
    rocket:
      'bg-gradient-to-br from-violet-400 to-fuchsia-600 text-white shadow-violet-500/50',
    activeRing: 'border-violet-300 ring-2 ring-violet-400/60',
  },
]

function laneTheme(idx: number): LaneTheme {
  return LANE_THEMES[idx % LANE_THEMES.length] ?? DEFAULT_LANE
}

function progressPercent(steps: number): number {
  return Math.max(
    0,
    Math.min(100, (steps / Math.max(1, props.targetSteps)) * 100),
  )
}
</script>

<template>
  <section class="shrink-0 space-y-2 px-4 py-2">
    <div
      v-for="(team, idx) in teams"
      :key="team.id"
      :data-testid="`rocket-lane-${idx}`"
      class="flex items-center gap-3 rounded-2xl border px-3 py-2 transition"
      :class="[
        laneTheme(team.colorIndex).rail,
        mode === 'TURN' && idx === activeTeamIndex
          ? laneTheme(team.colorIndex).activeRing
          : '',
      ]"
    >
      <div class="flex w-44 shrink-0 items-center justify-between gap-2">
        <button
          type="button"
          class="flex min-w-0 items-center gap-1.5 text-left"
          @click="emit('selectTeam', team.id)"
        >
          <Crown
            v-if="mode === 'TURN' && idx === activeTeamIndex"
            class="size-4 shrink-0 text-amber-300"
          />
          <span class="font-game truncate text-base font-bold text-white">
            {{ team.name }}
          </span>
        </button>

        <span
          v-if="turboStreak && team.streak >= 1"
          class="inline-flex shrink-0 items-center gap-0.5 rounded-full bg-orange-500/25 px-2 py-0.5 text-[11px] font-extrabold text-amber-300"
        >
          <Flame class="size-3" />
          {{ team.streak >= 2 ? 'TURBO' : '×1' }}
        </span>
      </div>

      <div
        class="relative flex h-11 flex-1 items-center rounded-xl bg-slate-950/75 px-3"
      >
        <div
          class="rocket-glide h-2.5 rounded-full bg-gradient-to-r"
          :class="laneTheme(team.colorIndex).fill"
          :style="{ width: `${progressPercent(team.steps)}%` }"
        />

        <div
          class="rocket-glide absolute top-1/2 flex size-9 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full shadow-lg"
          :class="laneTheme(team.colorIndex).rocket"
          :style="{
            left: `calc(${progressPercent(team.steps)}% * 0.92 + 4%)`,
          }"
        >
          <span
            aria-hidden="true"
            class="rocket-flame pointer-events-none absolute -left-3.5 h-3.5 rounded-l-full bg-gradient-to-l from-amber-300 via-orange-500 to-transparent"
            :class="turboStreak && team.streak >= 2 ? 'w-7' : 'w-4'"
          />
          <Rocket class="relative z-10 size-5 rotate-45" />
        </div>

        <Flag
          aria-hidden="true"
          class="pointer-events-none absolute right-2.5 size-4 text-amber-300/80"
        />
      </div>

      <div class="flex shrink-0 items-center gap-1.5">
        <span
          :data-testid="`rocket-steps-${idx}`"
          class="font-game w-12 text-right text-lg font-bold tabular-nums text-white"
        >
          {{ team.steps }}/{{ targetSteps }}
        </span>
        <button
          type="button"
          :aria-label="`Kurangi 1 langkah ${team.name}`"
          class="rounded-lg border border-white/15 bg-slate-900/90 px-2 py-1 text-xs font-bold text-rose-300 hover:bg-slate-800"
          @click="emit('nudgeStep', { teamId: team.id, delta: -1 })"
        >
          -1
        </button>
        <button
          type="button"
          :aria-label="`Tambah 1 langkah ${team.name}`"
          class="rounded-lg border border-white/15 bg-slate-900/90 px-2 py-1 text-xs font-bold text-emerald-300 hover:bg-slate-800"
          @click="emit('nudgeStep', { teamId: team.id, delta: 1 })"
        >
          +1
        </button>
      </div>
    </div>
  </section>
</template>
