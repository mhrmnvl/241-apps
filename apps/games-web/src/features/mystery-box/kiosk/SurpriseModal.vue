<script setup lang="ts">
import { computed } from 'vue'
import { vFocus } from '@/shared/focus/vFocus'
import type { SurpriseKind, TeamState } from '../domain/types'
import ConfettiLayer from './ConfettiLayer.vue'

const props = defineProps<{
  boxNumber: number
  badgeLabel?: string
  surpriseKind: SurpriseKind
  teams: TeamState[]
  activeTeamIndex: number
  basePoints: number
}>()

const emit = defineEmits<{
  apply: [targetTeamId?: string]
  cancel: []
}>()

const title = computed(
  () => props.badgeLabel ?? `Kotak #${props.boxNumber} · Kartu Kejutan`,
)
const activeTeam = computed(() => props.teams[props.activeTeamIndex])
const otherTeams = computed(() =>
  props.teams.filter((_, idx) => idx !== props.activeTeamIndex),
)
const bombPenalty = computed(() => Math.floor(props.basePoints / 2))

const artSrc = computed(() => {
  if (props.surpriseKind === 'BONUS') return '/game-art/surprise-bonus.webp'
  if (props.surpriseKind === 'BOMB') return '/game-art/surprise-bomb.webp'
  return '/game-art/surprise-swap.webp'
})

const artAlt = computed(() => {
  if (props.surpriseKind === 'BONUS') return 'Ilustrasi peti harta karun bonus'
  if (props.surpriseKind === 'BOMB') return 'Ilustrasi bom zonk'
  return 'Ilustrasi panah tukar skor'
})
</script>

<template>
  <div
    v-focus
    data-testid="surprise-modal"
    role="dialog"
    aria-modal="true"
    :aria-label="title"
    tabindex="-1"
    class="fixed inset-0 z-40 flex items-center justify-center bg-slate-950/90 p-4 outline-none backdrop-blur-md"
  >
    <ConfettiLayer v-if="surpriseKind === 'BONUS'" />

    <div
      class="modal-pop relative z-10 w-full max-w-2xl overflow-hidden rounded-3xl border-2 p-8 text-center text-white shadow-2xl"
      :class="
        surpriseKind === 'BONUS'
          ? 'border-emerald-300/80 bg-gradient-to-b from-emerald-900 via-emerald-950 to-slate-950 shadow-emerald-950/80'
          : surpriseKind === 'BOMB'
            ? 'border-rose-400/80 bg-gradient-to-b from-rose-900 via-rose-950 to-slate-950 shadow-rose-950/80'
            : 'border-amber-300/80 bg-gradient-to-b from-amber-900 via-amber-950 to-slate-950 shadow-amber-950/80'
      "
    >
      <span
        class="inline-block rounded-full border border-white/20 bg-white/10 px-4 py-1 text-xs font-extrabold uppercase tracking-widest text-white"
      >
        {{ title }}
      </span>

      <div class="my-6 flex justify-center">
        <div
          class="float-slow relative overflow-hidden rounded-3xl border-2 border-white/20 shadow-2xl"
        >
          <img
            :src="artSrc"
            :alt="artAlt"
            class="size-44 object-cover sm:size-52"
          />
        </div>
      </div>

      <h2 class="font-game text-4xl font-bold tracking-tight sm:text-5xl">
        {{
          surpriseKind === 'BONUS'
            ? `BONUS +${basePoints} POIN!`
            : surpriseKind === 'BOMB'
              ? `ZONK! -${bombPenalty} POIN`
              : 'TUKAR SKOR!'
        }}
      </h2>

      <p class="mt-3 text-xl font-medium text-white/90">
        <template v-if="surpriseKind === 'BONUS'">
          {{ activeTeam?.name }} mendapat tambahan {{ basePoints }} poin gratis!
        </template>
        <template v-else-if="surpriseKind === 'BOMB'">
          {{ activeTeam?.name }} kehilangan {{ bombPenalty }} poin (minimal 0).
        </template>
        <template v-else>
          {{ activeTeam?.name }} wajib menukar total skor dengan kelompok lain!
        </template>
      </p>

      <div class="mt-8 flex flex-wrap justify-center gap-3">
        <template v-if="surpriseKind === 'SWAP' && otherTeams.length > 1">
          <button
            v-for="target in otherTeams"
            :key="target.id"
            type="button"
            class="arcade-btn rounded-2xl bg-gradient-to-b from-amber-300 to-amber-500 px-6 py-3.5 text-xl font-extrabold text-slate-950"
            @click="emit('apply', target.id)"
          >
            Tukar dengan {{ target.name }} ({{ target.score }})
          </button>
        </template>

        <button
          v-else
          type="button"
          data-testid="apply-surprise-btn"
          class="arcade-btn rounded-2xl bg-white px-8 py-3.5 text-xl font-extrabold text-slate-950"
          @click="emit('apply')"
        >
          {{ surpriseKind === 'SWAP' ? 'Tukar Sekarang' : 'Terapkan & Lanjut' }}
        </button>

        <button
          type="button"
          class="rounded-2xl border border-white/25 bg-white/5 px-6 py-3.5 text-base font-semibold text-white transition hover:bg-white/15"
          @click="emit('cancel')"
        >
          Batal
        </button>
      </div>
    </div>
  </div>
</template>
