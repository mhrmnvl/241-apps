<script setup lang="ts">
import { computed } from 'vue'
import { Check, Coins, Eye, Sparkles, X } from '@lucide/vue'
import type {
  ChoiceKey,
  QuestionItem,
} from '@/features/question-bank/domain/types'
import { vFocus } from '@/shared/focus/vFocus'
import QuestionChoiceGrid from './QuestionChoiceGrid.vue'
import QuestionTimerPill from './QuestionTimerPill.vue'

const props = defineProps<{
  boxNumber: number
  badgeLabel?: string
  teamLabel?: string
  nextLabel?: string
  teamName: string
  question: QuestionItem
  points: number
  revealed: boolean
  selectedChoice: ChoiceKey | null
  resolved: boolean
  timerEnabled: boolean
  timerTotalSeconds?: number
  secondsLeft: number
  timerRunning: boolean
  timerExpired: boolean
}>()

const emit = defineEmits<{
  cancel: []
  revealAnswer: []
  judgeShort: [isCorrect: boolean]
  selectChoice: [key: ChoiceKey]
  closeResolved: []
  toggleTimer: []
  resetTimer: []
}>()

const title = computed(() => props.badgeLabel ?? `Kotak #${props.boxNumber}`)
</script>

<template>
  <div
    v-focus
    data-testid="question-modal"
    role="dialog"
    aria-modal="true"
    :aria-label="title"
    tabindex="-1"
    class="fixed inset-0 z-40 flex items-center justify-center bg-slate-950/90 p-4 outline-none backdrop-blur-md"
  >
    <div
      class="modal-pop relative flex max-h-[92vh] w-full max-w-4xl flex-col overflow-hidden rounded-3xl border-2 border-indigo-400/40 bg-gradient-to-b from-slate-900 to-slate-950 text-white shadow-2xl shadow-indigo-950/80"
    >
      <div
        class="h-2 w-full bg-gradient-to-r from-sky-400 via-indigo-500 to-amber-400"
      />

      <div class="flex flex-1 flex-col overflow-y-auto p-6">
        <div
          class="flex flex-wrap items-center justify-between gap-3 border-b border-white/10 pb-4"
        >
          <div class="flex flex-wrap items-center gap-2">
            <span
              class="font-game rounded-xl bg-gradient-to-r from-indigo-500 to-violet-600 px-3.5 py-1.5 text-base font-bold shadow"
            >
              {{ title }}
            </span>
            <span
              class="rounded-xl border border-sky-400/40 bg-sky-950/80 px-3.5 py-1.5 text-base font-bold text-sky-200"
            >
              {{ teamLabel ?? `Giliran: ${teamName}` }}
            </span>
            <span
              class="inline-flex items-center gap-1.5 rounded-xl border border-amber-400/40 bg-amber-950/70 px-3.5 py-1.5 text-base font-bold text-amber-300"
            >
              <Coins class="size-4" />
              {{ points }} Poin
            </span>
          </div>

          <div class="flex items-center gap-2">
            <QuestionTimerPill
              v-if="timerEnabled && !resolved"
              :seconds-left="secondsLeft"
              :total-seconds="timerTotalSeconds"
              :running="timerRunning"
              :expired="timerExpired"
              @toggle="emit('toggleTimer')"
              @reset="emit('resetTimer')"
            />

            <button
              v-if="!resolved"
              type="button"
              data-testid="cancel-box-btn"
              class="rounded-xl border border-white/15 bg-slate-800 px-3.5 py-2 text-sm font-semibold text-slate-200 transition hover:bg-slate-700"
              @click="emit('cancel')"
            >
              Tutup (Batal)
            </button>
          </div>
        </div>

        <div class="my-6 space-y-6">
          <div
            v-if="question.imageDataUrl"
            class="mx-auto max-w-2xl overflow-hidden rounded-2xl border border-white/15 bg-slate-950/80 p-2 shadow-inner"
          >
            <img
              :src="question.imageDataUrl"
              alt="Gambar soal"
              class="mx-auto max-h-64 rounded-xl object-contain"
            />
          </div>

          <p
            data-testid="question-prompt"
            class="whitespace-pre-line text-center text-2xl font-bold leading-snug text-white sm:text-3xl lg:text-4xl"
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
              class="modal-pop rounded-2xl border-2 border-emerald-400 bg-gradient-to-b from-emerald-950 to-teal-950 p-5 shadow-lg shadow-emerald-950/60"
            >
              <p
                class="inline-flex items-center gap-1.5 text-xs font-bold uppercase tracking-widest text-emerald-300"
              >
                <Sparkles class="size-3.5" />
                Kunci Jawaban
              </p>
              <p
                class="font-game mt-1 whitespace-pre-line text-3xl font-bold text-white sm:text-4xl"
              >
                {{ question.answer }}
              </p>
            </div>
            <button
              v-else
              type="button"
              data-testid="reveal-answer-btn"
              class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-8 py-3.5 text-xl font-bold text-white"
              @click="emit('revealAnswer')"
            >
              <Eye class="size-5" />
              Lihat Jawaban
            </button>
          </div>
        </div>

        <div
          v-if="question.type === 'SHORT_ANSWER' || resolved"
          data-testid="question-modal-footer"
          class="mt-auto flex flex-wrap justify-center gap-4 border-t border-white/10 pt-4"
        >
          <slot name="footer">
            <template v-if="question.type === 'SHORT_ANSWER'">
              <button
                type="button"
                data-testid="judge-wrong-btn"
                class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-rose-500 to-rose-700 px-8 py-3.5 text-xl font-extrabold text-white"
                @click="emit('judgeShort', false)"
              >
                <X class="size-6" />
                Salah (0)
              </button>
              <button
                type="button"
                data-testid="judge-correct-btn"
                class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-emerald-500 to-emerald-700 px-8 py-3.5 text-xl font-extrabold text-white"
                @click="emit('judgeShort', true)"
              >
                <Check class="size-6" />
                Benar (+{{ points }})
              </button>
            </template>

            <button
              v-else-if="resolved"
              type="button"
              data-testid="next-board-btn"
              class="arcade-btn rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-10 py-3.5 text-xl font-extrabold text-white"
              @click="emit('closeResolved')"
            >
              {{ nextLabel ?? 'Lanjut ke Papan' }}
            </button>
          </slot>
        </div>
      </div>
    </div>
  </div>
</template>
