<script setup lang="ts">
import { Crown, Lock, Shield, Star } from '@lucide/vue'
import type { TeamState } from '@/features/mystery-box/domain/types'
import type { BingoCell, BingoGridSize } from '../domain/types'

const props = defineProps<{
  cells: BingoCell[]
  gridSize: BingoGridSize
  teams: TeamState[]
  winningIndices: Set<number>
}>()

const emit = defineEmits<{
  openCell: [index: number]
}>()

const OWNER_STYLES = [
  'border-sky-300 bg-gradient-to-br from-sky-500 to-blue-700 text-white shadow-sky-900/70',
  'border-emerald-300 bg-gradient-to-br from-emerald-500 to-teal-700 text-white shadow-emerald-900/70',
  'border-amber-300 bg-gradient-to-br from-amber-400 to-orange-600 text-slate-950 shadow-amber-900/70',
] as const

function ownerTeam(teamId: string | null): TeamState | null {
  if (!teamId) return null
  return props.teams.find((t) => t.id === teamId) ?? null
}

function ownerStyle(teamId: string | null): string {
  const team = ownerTeam(teamId)
  if (!team) return ''
  return OWNER_STYLES[team.colorIndex % OWNER_STYLES.length] ?? OWNER_STYLES[0]
}
</script>

<template>
  <div class="flex min-h-0 flex-1 items-center justify-center px-4 pb-4 pt-1">
    <section
      class="grid h-full max-h-[620px] w-full max-w-4xl gap-3"
      :style="{
        gridTemplateColumns: `repeat(${gridSize}, minmax(0, 1fr))`,
        gridTemplateRows: `repeat(${gridSize}, minmax(0, 1fr))`,
      }"
    >
      <button
        v-for="cell in cells"
        :key="cell.index"
        type="button"
        :data-testid="`bingo-cell-${cell.index}`"
        :disabled="cell.ownerTeamId !== null || cell.blocked"
        class="mystery-tile group flex h-full w-full min-h-0 flex-col items-center justify-center rounded-3xl border-2 p-2 shadow-lg transition disabled:cursor-not-allowed"
        :class="[
          cell.ownerTeamId
            ? `score-pop ${ownerStyle(cell.ownerTeamId)}`
            : cell.blocked
              ? 'border-slate-800 bg-slate-950/60 text-slate-600'
              : 'border-indigo-400/35 bg-slate-900/75 text-white hover:border-amber-300/80 hover:bg-slate-800/90',
          winningIndices.has(cell.index)
            ? 'ring-4 ring-amber-300/90 shadow-amber-400/40'
            : '',
        ]"
        @click="emit('openCell', cell.index)"
      >
        <template v-if="cell.ownerTeamId">
          <Shield
            v-if="(ownerTeam(cell.ownerTeamId)?.colorIndex ?? 0) % 3 === 0"
            class="size-10 drop-shadow sm:size-12"
          />
          <Star
            v-else-if="(ownerTeam(cell.ownerTeamId)?.colorIndex ?? 0) % 3 === 1"
            class="size-10 drop-shadow sm:size-12"
          />
          <Crown
            v-else
            class="size-10 drop-shadow sm:size-12"
          />
          <span
            class="font-game mt-1 truncate max-w-full px-2 text-base font-bold sm:text-lg"
          >
            {{ ownerTeam(cell.ownerTeamId)?.name }}
          </span>
        </template>

        <template v-else-if="cell.blocked">
          <Lock class="size-7 text-slate-600" />
          <span class="font-game mt-1 text-xs font-bold text-slate-600">
            Terkunci
          </span>
        </template>

        <template v-else>
          <span
            class="font-game text-4xl font-bold tracking-tight text-indigo-100 tabular-nums transition-transform duration-200 group-hover:scale-110 group-hover:text-amber-300 sm:text-5xl"
          >
            {{ cell.number }}
          </span>
          <span
            class="mt-1 rounded-full bg-white/10 px-2.5 py-0.5 text-[11px] font-bold uppercase tracking-wider text-slate-300 opacity-0 transition-opacity group-hover:opacity-100"
          >
            Rebut Petak
          </span>
        </template>
      </button>
    </section>
  </div>
</template>
