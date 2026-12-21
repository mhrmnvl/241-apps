<script setup lang="ts">
import { Check, Coins, Eye, SkipForward, Sparkles } from '@lucide/vue'
import QuestionChoiceGrid from '@/features/mystery-box/kiosk/QuestionChoiceGrid.vue'
import type {
  ChoiceKey,
  QuestionItem,
} from '@/features/question-bank/domain/types'

defineProps<{
  question: QuestionItem
  questionNumber: number
  points: number
  revealed: boolean
  feedback: { tone: 'good' | 'bad'; text: string } | null
}>()

const emit = defineEmits<{
  reveal: []
  judgeShort: [isCorrect: boolean]
  selectChoice: [key: ChoiceKey]
}>()
</script>

<template>
  <div
    data-testid="bomb-question-panel"
    class="flex min-h-0 flex-1 flex-col overflow-y-auto rounded-3xl border-2 border-indigo-400/35 bg-gradient-to-b from-slate-900/95 to-slate-950/95 p-6 shadow-2xl"
  >
    <div class="flex flex-wrap items-center justify-between gap-2 pb-4">
      <div class="flex items-center gap-2">
        <span
          class="font-game rounded-xl bg-gradient-to-r from-rose-500 to-orange-500 px-3.5 py-1 text-sm font-bold text-white"
        >
          Soal #{{ questionNumber }}
        </span>
        <span
          class="inline-flex items-center gap-1 rounded-xl border border-amber-400/40 bg-amber-950/70 px-3 py-1 text-sm font-bold text-amber-300"
        >
          <Coins class="size-4" />
          +{{ points }} Poin
        </span>
      </div>

      <span
        v-if="feedback"
        class="modal-pop rounded-full px-3.5 py-1 text-sm font-extrabold"
        :class="
          feedback.tone === 'good'
            ? 'bg-emerald-500/20 text-emerald-300'
            : 'bg-rose-500/20 text-rose-300'
        "
      >
        {{ feedback.text }}
      </span>
    </div>

    <div class="my-auto space-y-6">
      <div
        v-if="question.imageDataUrl"
        class="mx-auto max-w-xl overflow-hidden rounded-2xl border border-white/15 bg-slate-950/80 p-2"
      >
        <img
          :src="question.imageDataUrl"
          alt="Gambar soal"
          class="mx-auto max-h-48 rounded-xl object-contain"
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
        :selected-choice="null"
        :resolved="false"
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

        <div class="flex flex-wrap justify-center gap-3 pt-2">
          <button
            v-if="!revealed"
            type="button"
            data-testid="bomb-reveal-btn"
            class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-indigo-500 to-indigo-700 px-6 py-3 text-lg font-bold text-white"
            @click="emit('reveal')"
          >
            <Eye class="size-5" />
            Lihat Kunci
          </button>
          <button
            type="button"
            data-testid="bomb-wrong-btn"
            class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-rose-500 to-rose-700 px-6 py-3 text-lg font-extrabold text-white"
            @click="emit('judgeShort', false)"
          >
            <SkipForward class="size-5" />
            Salah / Lewati
          </button>
          <button
            type="button"
            data-testid="bomb-correct-btn"
            class="arcade-btn inline-flex items-center gap-2 rounded-2xl bg-gradient-to-b from-emerald-500 to-emerald-700 px-7 py-3 text-lg font-extrabold text-white"
            @click="emit('judgeShort', true)"
          >
            <Check class="size-5" />
            Benar · Oper Bom! (+{{ points }})
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
