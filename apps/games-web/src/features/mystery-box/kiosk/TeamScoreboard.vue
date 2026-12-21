<script setup lang="ts">
import { onUnmounted, ref, watch } from 'vue'
import { Crown } from '@lucide/vue'
import type { TeamState } from '../domain/types'

const props = defineProps<{
  teams: TeamState[]
  activeTeamIndex: number
}>()

const emit = defineEmits<{
  selectTeam: [teamId: string]
  adjustScore: [payload: { teamId: string; delta: number }]
}>()

interface ScorePopup {
  delta: number
  nonce: number
}

const popups = ref<Record<string, ScorePopup>>({})
const prevScores = new Map<string, number>()
const clearTimers = new Map<string, number>()
let popupNonce = 0

watch(
  () => props.teams.map((t) => `${t.id}:${t.score}`),
  () => {
    for (const team of props.teams) {
      const prev = prevScores.get(team.id)
      prevScores.set(team.id, team.score)
      if (prev !== undefined && prev !== team.score) {
        popupNonce += 1
        popups.value = {
          ...popups.value,
          [team.id]: { delta: team.score - prev, nonce: popupNonce },
        }
        const oldTimer = clearTimers.get(team.id)
        if (oldTimer !== undefined) window.clearTimeout(oldTimer)
        clearTimers.set(
          team.id,
          window.setTimeout(() => {
            const { [team.id]: _removed, ...rest } = popups.value
            void _removed
            popups.value = rest
            clearTimers.delete(team.id)
          }, 1150),
        )
      }
    }
  },
  { immediate: true },
)

onUnmounted(() => {
  for (const id of clearTimers.values()) window.clearTimeout(id)
  clearTimers.clear()
})

interface TeamTheme {
  shell: string
  activeRing: string
  badge: string
  accent: string
}

const DEFAULT_THEME: TeamTheme = {
  shell: 'border-sky-400/50 bg-gradient-to-br from-sky-950/90 to-slate-900/95',
  activeRing:
    'border-sky-300 ring-4 ring-sky-400/50 shadow-xl shadow-sky-950/80',
  badge: 'bg-sky-300 text-slate-950',
  accent: 'from-sky-400 to-cyan-300',
}

const TEAM_THEMES: readonly TeamTheme[] = [
  DEFAULT_THEME,
  {
    shell:
      'border-emerald-400/50 bg-gradient-to-br from-emerald-950/90 to-slate-900/95',
    activeRing:
      'border-emerald-300 ring-4 ring-emerald-400/50 shadow-xl shadow-emerald-950/80',
    badge: 'bg-emerald-300 text-slate-950',
    accent: 'from-emerald-400 to-teal-300',
  },
  {
    shell:
      'border-amber-400/50 bg-gradient-to-br from-amber-950/90 to-slate-900/95',
    activeRing:
      'border-amber-300 ring-4 ring-amber-400/50 shadow-xl shadow-amber-950/80',
    badge: 'bg-amber-300 text-slate-950',
    accent: 'from-amber-400 to-yellow-300',
  },
  {
    shell:
      'border-fuchsia-400/50 bg-gradient-to-br from-fuchsia-950/90 to-slate-900/95',
    activeRing:
      'border-fuchsia-300 ring-4 ring-fuchsia-400/50 shadow-xl shadow-fuchsia-950/80',
    badge: 'bg-fuchsia-300 text-slate-950',
    accent: 'from-fuchsia-400 to-pink-300',
  },
]

function getTheme(colorIndex: number): TeamTheme {
  return TEAM_THEMES[colorIndex % TEAM_THEMES.length] ?? DEFAULT_THEME
}
</script>

<template>
  <section
    class="grid shrink-0 gap-3 px-4 py-3"
    :class="
      teams.length === 2
        ? 'grid-cols-2'
        : teams.length === 3
          ? 'grid-cols-3'
          : 'grid-cols-2 lg:grid-cols-4'
    "
  >
    <div
      v-for="(team, idx) in teams"
      :key="team.id"
      class="relative overflow-hidden rounded-2xl border-2 px-4 py-3 text-white transition-all duration-200"
      :class="[
        getTheme(team.colorIndex).shell,
        idx === activeTeamIndex
          ? `${getTheme(team.colorIndex).activeRing} scale-[1.01]`
          : 'opacity-70 hover:opacity-100',
      ]"
    >
      <div
        class="absolute inset-x-0 top-0 h-1.5 bg-gradient-to-r"
        :class="getTheme(team.colorIndex).accent"
      />

      <div class="flex items-center justify-between gap-3 pt-1">
        <button
          type="button"
          class="min-w-0 flex-1 text-left"
          :aria-label="`Pilih giliran ${team.name}`"
          @click="emit('selectTeam', team.id)"
        >
          <div class="flex items-center gap-2">
            <span
              v-if="idx === activeTeamIndex"
              class="inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs font-extrabold tracking-wide"
              :class="getTheme(team.colorIndex).badge"
            >
              <Crown class="size-3.5" />
              GILIRAN
            </span>
            <span class="font-game truncate text-lg font-bold sm:text-xl">
              {{ team.name }}
            </span>
          </div>
          <div class="relative inline-flex items-baseline gap-2">
            <p
              :key="`${team.id}-${popups[team.id]?.nonce ?? 0}`"
              :data-testid="`team-score-${idx}`"
              class="font-game mt-0.5 text-4xl font-bold tracking-tight tabular-nums drop-shadow-sm"
              :class="popups[team.id] ? 'score-pop' : ''"
            >
              {{ team.score }}
            </p>
            <span
              v-if="popups[team.id]"
              :key="`delta-${popups[team.id]?.nonce}`"
              class="score-delta-float font-game pointer-events-none rounded-full px-2 py-0.5 text-base font-extrabold shadow-lg"
              :class="
                (popups[team.id]?.delta ?? 0) > 0
                  ? 'bg-emerald-400 text-slate-950'
                  : 'bg-rose-500 text-white'
              "
            >
              {{ (popups[team.id]?.delta ?? 0) > 0 ? '+' : ''
              }}{{ popups[team.id]?.delta }}
            </span>
          </div>
        </button>

        <div class="flex shrink-0 flex-col gap-1.5 sm:flex-row">
          <button
            type="button"
            class="rounded-xl border border-white/15 bg-slate-950/70 px-3 py-1.5 text-sm font-bold text-rose-200 transition hover:border-rose-400/50 hover:bg-rose-950/80"
            :aria-label="`Kurangi 50 skor ${team.name}`"
            @click="emit('adjustScore', { teamId: team.id, delta: -50 })"
          >
            -50
          </button>
          <button
            type="button"
            class="rounded-xl border border-white/15 bg-slate-950/70 px-3 py-1.5 text-sm font-bold text-emerald-200 transition hover:border-emerald-400/50 hover:bg-emerald-950/80"
            :aria-label="`Tambah 50 skor ${team.name}`"
            @click="emit('adjustScore', { teamId: team.id, delta: 50 })"
          >
            +50
          </button>
        </div>
      </div>
    </div>
  </section>
</template>
