<script setup lang="ts">
import { ArrowRight, Flame } from '@lucide/vue'
import { vModal } from '@/shared/focus/vModal'

defineProps<{
  victimName: string
  penalty: number
  isFinalRound: boolean
}>()

const emit = defineEmits<{
  proceed: []
}>()
</script>

<template>
  <div
    v-modal
    data-testid="bomb-explosion-overlay"
    role="dialog"
    aria-modal="true"
    aria-label="Waktu Habis!"
    tabindex="-1"
    class="fixed inset-0 z-40 flex items-center justify-center bg-rose-950/90 p-4 outline-none backdrop-blur-md"
  >
    <div
      class="explosion-bang w-full max-w-xl rounded-3xl border-2 border-rose-400 bg-gradient-to-b from-rose-900 via-rose-950 to-slate-950 p-8 text-center text-white shadow-2xl"
    >
      <span
        class="inline-flex items-center gap-1.5 rounded-full bg-rose-500/25 px-4 py-1 text-xs font-extrabold uppercase tracking-widest text-rose-200"
      >
        <Flame class="size-4" />
        Waktu Habis!
      </span>

      <div class="my-5 flex justify-center">
        <div
          class="timer-urgent overflow-hidden rounded-3xl border-2 border-rose-300/60 shadow-2xl"
        >
          <img
            src="/game-art/surprise-bomb.webp"
            alt="Bom meledak"
            class="size-44 object-cover"
          />
        </div>
      </div>

      <h2 class="font-game text-5xl font-bold tracking-tight text-amber-300">
        DUAAR!!
      </h2>
      <p class="mt-3 text-2xl font-bold text-white">
        Bom meledak di tangan {{ victimName }}!
      </p>
      <p
        v-if="penalty > 0"
        class="mt-1 text-lg text-rose-200"
      >
        {{ victimName }} terkena penalti -{{ penalty }} poin (minimal 0).
      </p>

      <button
        type="button"
        data-testid="bomb-next-round-btn"
        class="arcade-btn font-game mt-7 inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-amber-300 to-orange-500 px-8 py-4 text-2xl font-extrabold text-slate-950"
        @click="emit('proceed')"
      >
        {{ isFinalRound ? 'Lihat Podium Akhir' : 'Lanjut Ronde Berikutnya' }}
        <ArrowRight class="size-6" />
      </button>
    </div>
  </div>
</template>
