<script setup lang="ts">
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import {
  answerText,
  booleanAnswer,
  chosenKeys,
  type GradingItem,
} from '@/features/exam-grading/types'

defineProps<{ item: GradingItem }>()

const TF_OPTIONS = [
  { value: true, label: 'Benar' },
  { value: false, label: 'Salah' },
] as const

const isChosenChoice = (item: GradingItem, key: string): boolean =>
  chosenKeys(item.answer).includes(key)

const isCorrectChoice = (item: GradingItem, key: string): boolean =>
  (item.correctKeys ?? []).includes(key)

const acceptedTextOf = (item: GradingItem): string => {
  const list = (item.acceptedAnswers ?? []).filter((text) => text.trim() !== '')
  return list.join(' / ') || '-'
}

const writtenAnswerOf = (item: GradingItem): string =>
  answerText(item.answer).trim() || '-'

const hasTrueFalseAnswer = (item: GradingItem): boolean =>
  booleanAnswer(item.answer) !== undefined
</script>

<template>
  <template v-if="item.choices && item.choices.length > 0">
    <div class="item-head">
      <span class="item-label">Pilihan</span>
      <span
        v-if="chosenKeys(item.answer).length === 0"
        class="item-note"
      >
        Tidak dijawab
      </span>
    </div>
    <div class="choice-list">
      <div
        v-for="choice in item.choices"
        :key="choice.key"
        class="choice-item"
        :class="{ 'is-correct': isCorrectChoice(item, choice.key) }"
      >
        <span class="choice-key">{{ choice.key }}.</span>
        <div class="choice-text">
          <QuestionHtml :html="choice.html" />
        </div>
        <span class="choice-flags">
          <span
            v-if="isChosenChoice(item, choice.key)"
            class="choice-picked"
          >
            Dipilih
          </span>
          <span
            v-if="isCorrectChoice(item, choice.key)"
            class="choice-mark"
          >
            ✓
          </span>
        </span>
      </div>
    </div>
  </template>

  <template v-else-if="item.type === 'TRUE_FALSE'">
    <div class="item-head">
      <span class="item-label">Pilihan</span>
      <span
        v-if="!hasTrueFalseAnswer(item)"
        class="item-note"
      >
        Tidak dijawab
      </span>
    </div>
    <div class="tf-list">
      <span
        v-for="opt in TF_OPTIONS"
        :key="String(opt.value)"
        class="tf-option"
        :class="{ 'is-correct': item.correctValue === opt.value }"
      >
        <span>{{ opt.label }}</span>
        <span
          v-if="booleanAnswer(item.answer) === opt.value"
          class="choice-picked"
        >
          Dipilih
        </span>
        <span
          v-if="item.correctValue === opt.value"
          class="choice-mark"
        >
          ✓
        </span>
      </span>
    </div>
  </template>

  <template v-else-if="item.type === 'SHORT_ANSWER'">
    <p class="item-label">Jawaban Siswa</p>
    <p>{{ writtenAnswerOf(item) }}</p>
    <p class="item-label mt-1">Kunci Jawaban</p>
    <p>{{ acceptedTextOf(item) }}</p>
  </template>

  <template v-else>
    <p class="item-label">Jawaban Siswa</p>
    <p>{{ writtenAnswerOf(item) }}</p>
    <template v-if="item.guideHtml?.trim()">
      <p class="item-label mt-1">Pedoman Penilaian</p>
      <QuestionHtml :html="item.guideHtml" />
    </template>
    <template v-if="item.note?.trim()">
      <p class="item-label mt-1">Catatan Pemeriksa</p>
      <p>{{ item.note }}</p>
    </template>
  </template>
</template>

<style scoped src="./grading-recap-sheet.css" />
