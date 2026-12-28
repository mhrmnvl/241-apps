<script setup lang="ts">
import { Crown, Home, Medal, RotateCcw, Undo2 } from '@lucide/vue'
import { vModal } from '@/shared/focus/vModal'
import type { TeamRanking } from '../domain/types'
import ConfettiLayer from './ConfettiLayer.vue'

defineProps<{
  packTitle: string
  rankings: TeamRanking[]
  canUndo: boolean
}>()

const emit = defineEmits<{
  undo: []
  replay: []
  exitHub: []
}>()

function rankBadgeClass(rank: number): string {
  if (rank === 1)
    return 'bg-gradient-to-b from-amber-300 to-amber-500 text-slate-950'
  if (rank === 2)
    return 'bg-gradient-to-b from-slate-200 to-slate-400 text-slate-950'
  if (rank === 3)
    return 'bg-gradient-to-b from-orange-400 to-amber-700 text-white'
  return 'bg-slate-700 text-slate-200'
}
</script>

<template>
  <div
    v-modal
    data-testid="podium-overlay"
    role="dialog"
    aria-modal="true"
    aria-label="Permainan Selesai!"
    tabindex="-1"
    class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/95 p-6 text-white outline-none backdrop-blur-md"
  >
    <ConfettiLayer />

    <div
      class="modal-pop relative z-10 w-full max-w-2xl overflow-hidden rounded-3xl border-2 border-amber-400/70 bg-gradient-to-b from-slate-900 via-slate-900 to-slate-950 p-8 text-center shadow-2xl shadow-amber-950/40"
    >
      <div class="flex justify-center">
        <div
          class="float-slow overflow-hidden rounded-3xl border-2 border-amber-400/40 shadow-xl shadow-amber-950/50"
        >
          <img
            src="/game-art/podium-trophy.webp"
            alt="Trofi juara 241 Games"
            class="size-36 object-cover sm:size-44"
          />
        </div>
      </div>

      <h2 class="font-game mt-4 text-4xl font-bold tracking-tight sm:text-5xl">
        Permainan Selesai!
      </h2>
      <p class="mt-1 text-base text-slate-300">{{ packTitle }}</p>

      <div class="mt-6 space-y-3">
        <div
          v-for="entry in rankings"
          :key="entry.team.id"
          class="flex items-center justify-between rounded-2xl border-2 px-5 py-4 transition"
          :class="
            entry.rank === 1
              ? 'border-amber-400 bg-gradient-to-r from-amber-500/25 via-amber-400/15 to-amber-500/25 shadow-lg shadow-amber-950/50'
              : 'border-white/10 bg-slate-800/80'
          "
        >
          <div class="flex items-center gap-3">
            <span
              class="font-game flex size-11 items-center justify-center rounded-xl text-xl font-bold shadow"
              :class="rankBadgeClass(entry.rank)"
            >
              <Crown
                v-if="entry.rank === 1"
                class="size-6"
              />
              <Medal
                v-else-if="entry.rank <= 3"
                class="size-6"
              />
              <template v-else>#{{ entry.rank }}</template>
            </span>
            <div class="text-left">
              <div class="flex items-center gap-2">
                <span class="font-game text-2xl font-bold">
                  {{ entry.team.name }}
                </span>
                <span
                  v-if="entry.isTied"
                  class="rounded-full bg-white/15 px-2.5 py-0.5 text-xs font-bold uppercase text-amber-200"
                >
                  Seri
                </span>
              </div>
              <span class="text-xs font-semibold uppercase text-slate-400">
                Peringkat #{{ entry.rank }}
              </span>
            </div>
          </div>

          <span
            class="font-game text-4xl font-bold tabular-nums text-amber-300"
          >
            {{ entry.team.score }}
          </span>
        </div>
      </div>

      <div class="mt-8 flex flex-wrap justify-center gap-3">
        <button
          v-if="canUndo"
          type="button"
          data-testid="podium-undo-btn"
          class="inline-flex items-center gap-2 rounded-2xl border border-amber-400/60 bg-slate-800 px-6 py-3 text-lg font-bold text-amber-200 transition hover:bg-slate-700"
          @click="emit('undo')"
        >
          <Undo2 class="size-5" />
          Undo (Kembali ke Papan)
        </button>
        <button
          type="button"
          class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-6 py-3 text-lg font-extrabold text-white"
          @click="emit('replay')"
        >
          <RotateCcw class="size-5" />
          Main Lagi (Paket Sama)
        </button>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-2xl border border-white/15 bg-slate-800 px-6 py-3 text-lg font-bold text-white transition hover:bg-slate-700"
          @click="emit('exitHub')"
        >
          <Home class="size-5" />
          Kembali ke Hub
        </button>
      </div>
    </div>
  </div>
</template>
