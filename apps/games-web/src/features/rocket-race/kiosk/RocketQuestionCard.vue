<script setup lang="ts">
import { computed } from 'vue'
import { Check, Eye, Sparkles, X } from '@lucide/vue'
import QuestionChoiceGrid from '@/features/mystery-box/kiosk/QuestionChoiceGrid.vue'
import QuestionTimerPill from '@/features/mystery-box/kiosk/QuestionTimerPill.vue'
import RebutanFooterBar from '@/features/spin-wheel/kiosk/RebutanFooterBar.vue'
import type {
  ChoiceKey,
  QuestionItem,
} from '@/features/question-bank/domain/types'
import type { RocketMode, RocketTeam } from '../domain/types'

const props = defineProps<{
  question: QuestionItem
  questionNumber: number
  mode: RocketMode
  teams: RocketTeam[]
  activeTeamName: string
  revealed: boolean
  selectedChoice: ChoiceKey | null
  resolved: boolean
  rebutanWinnerPending: boolean
  timerEnabled: boolean
  timerTotalSeconds: number
  secondsLeft: number
  timerRunning: boolean
  timerExpired: boolean
}>()

const emit = defineEmits<{
  reveal: []
  judgeShort: [isCorrect: boolean, winnerTeamId?: string]
  selectChoice: [key: ChoiceKey]
  awardRebutan: [teamId: string | null]
  closeResolved: []
  toggleTimer: []
  resetTimer: []
}>()

const rebutanTeamsAsScore = computed(() =>
  props.teams.map((t) => ({
    id: t.id,
    name: t.name,
    score: t.steps,
    colorIndex: t.colorIndex,
  })),
)

const needsRebutanPick = computed(() => {
  if (props.mode !== 'REBUTAN') return false
  if (props.question.type === 'SHORT_ANSWER') return true
  return props.resolved && props.rebutanWinnerPending
})
</script>

<template>
  <section
    data-testid="rocket-question-card"
    class="mx-4 mb-4 flex min-h-0 flex-1 flex-col overflow-y-auto rounded-3xl border-2 border-indigo-400/35 bg-gradient-to-b from-slate-900/95 to-slate-950/95 p-6 shadow-2xl"
  >
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b border-white/10 pb-3"
    >
      <div class="flex flex-wrap items-center gap-2">
        <span
          class="font-game rounded-xl bg-gradient-to-r from-indigo-500 to-violet-600 px-3.5 py-1 text-sm font-bold text-white"
        >
          Soal #{{ questionNumber }}
        </span>
        <span
          class="rounded-xl border border-sky-400/40 bg-sky-950/80 px-3.5 py-1 text-sm font-bold text-sky-200"
        >
          {{
            mode === 'REBUTAN'
              ? 'Rebutan · Semua Roket'
              : `Giliran: ${activeTeamName}`
          }}
        </span>
      </div>

      <QuestionTimerPill
        v-if="timerEnabled && !resolved"
        :seconds-left="secondsLeft"
        :total-seconds="timerTotalSeconds"
        :running="timerRunning"
        :expired="timerExpired"
        @toggle="emit('toggleTimer')"
        @reset="emit('resetTimer')"
      />
    </div>

    <div class="my-auto space-y-4 py-4">
      <div
        v-if="question.imageDataUrl"
        class="mx-auto max-w-xl overflow-hidden rounded-2xl border border-white/15 bg-slate-950/80 p-2"
      >
        <img
          :src="question.imageDataUrl"
          alt="Gambar soal"
          class="mx-auto max-h-40 rounded-xl object-contain"
        />
      </div>

      <p
        class="whitespace-pre-line text-center text-2xl font-bold leading-snug text-white sm:text-3xl"
      >
        {{ question.prompt }}
      </p>

      <QuestionChoiceGrid
        v-if="question.type === 'MULTIPLE_CHOICE'"
        :options="question.options"
        :correct-key="question.correctKey"
        :selected-choice="selectedChoice"
        :resolved="resolved"
        @select="emit('selectChoice', $event)"
      />

      <div
        v-else
        class="space-y-4 text-center"
      >
        <div
          v-if="revealed"
          class="modal-pop rounded-2xl border-2 border-emerald-400 bg-emerald-950/80 p-4"
        >
          <p
            class="inline-flex items-center gap-1 text-xs font-bold uppercase tracking-widest text-emerald-300"
          >
            <Sparkles class="size-3.5" />
            Kunci Jawaban
          </p>
          <p class="font-game mt-1 whitespace-pre-line text-3xl font-bold">
            {{ question.answer }}
          </p>
        </div>
        <button
          v-else
          type="button"
          data-testid="rocket-reveal-btn"
          class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-6 py-3 text-lg font-bold text-white"
          @click="emit('reveal')"
        >
          <Eye class="size-5" />
          Lihat Kunci Jawaban
        </button>
      </div>
    </div>

    <div
      v-if="question.type === 'SHORT_ANSWER' || resolved"
      class="mt-auto flex flex-wrap justify-center gap-3 border-t border-white/10 pt-4"
    >
      <RebutanFooterBar
        v-if="needsRebutanPick"
        :teams="rebutanTeamsAsScore"
        :points="1"
        @pick-team="
          question.type === 'SHORT_ANSWER'
            ? emit('judgeShort', true, $event)
            : emit('awardRebutan', $event)
        "
        @pick-none="
          question.type === 'SHORT_ANSWER'
            ? emit('judgeShort', false)
            : emit('awardRebutan', null)
        "
      />

      <template v-else-if="question.type === 'SHORT_ANSWER'">
        <button
          type="button"
          data-testid="rocket-wrong-btn"
          class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-rose-500 to-rose-700 px-7 py-3 text-lg font-extrabold text-white"
          @click="emit('judgeShort', false)"
        >
          <X class="size-5" />
          Salah (Diam)
        </button>
        <button
          type="button"
          data-testid="rocket-correct-btn"
          class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-emerald-500 to-emerald-700 px-7 py-3 text-lg font-extrabold text-white"
          @click="emit('judgeShort', true)"
        >
          <Check class="size-5" />
          Benar · Melaju!
        </button>
      </template>

      <button
        v-else-if="resolved"
        type="button"
        data-testid="rocket-next-btn"
        class="arcade-btn rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-10 py-3 text-lg font-extrabold text-white"
        @click="emit('closeResolved')"
      >
        Soal Berikutnya
      </button>
    </div>
  </section>
</template>
