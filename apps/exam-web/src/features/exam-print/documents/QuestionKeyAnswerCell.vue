<script setup lang="ts">
import QuestionHtml from '@/features/exam-bank/components/QuestionHtml.vue'
import type {
  Choice,
  ChoiceKey,
  EssayContent,
  MultipleChoiceContent,
  MultipleResponseContent,
  ShortAnswerContent,
  TrueFalseContent,
} from '@/features/exam-bank/types'
import type { ExamPackagePrintItem } from '@/features/exam-package/types'

defineProps<{ item: ExamPackagePrintItem }>()

const choicesOf = (item: ExamPackagePrintItem): Choice[] => {
  if (item.type === 'MULTIPLE_CHOICE' || item.type === 'MULTIPLE_RESPONSE') {
    return (item.content as MultipleChoiceContent | MultipleResponseContent)
      .choices
  }
  return []
}

const isCorrectChoice = (
  item: ExamPackagePrintItem,
  key: ChoiceKey,
): boolean => {
  if (item.resolution === 'BONUS_ALL') return false
  if (item.type === 'MULTIPLE_CHOICE') {
    return (item.content as MultipleChoiceContent).answer.key === key
  }
  if (item.type === 'MULTIPLE_RESPONSE') {
    return (item.content as MultipleResponseContent).answer.keys.includes(key)
  }
  return false
}

const trueFalseValue = (item: ExamPackagePrintItem): boolean | null => {
  if (item.resolution === 'BONUS_ALL' || item.type !== 'TRUE_FALSE') {
    return null
  }
  return (item.content as TrueFalseContent).answer.value
}

const shortAnswerText = (item: ExamPackagePrintItem): string => {
  const answer = (item.content as ShortAnswerContent).answer
  const accepted = answer.accepted.filter((text) => text.trim() !== '')
  const text = accepted.join(' / ') || '-'
  return answer.ignoreHarakat ? `${text} (abaikan harakat)` : text
}

const essayGuideOf = (item: ExamPackagePrintItem): string =>
  (item.content as EssayContent).guideHtml?.trim() ?? ''

const resolutionNote = (item: ExamPackagePrintItem): string => {
  if (item.resolution === 'BONUS_ALL') return 'Bonus (semua jawaban benar)'
  if (item.resolution === 'KEY_OVERRIDE') return 'Penyesuaian kunci'
  return ''
}
</script>

<template>
  <template v-if="choicesOf(item).length > 0">
    <div class="item-head">
      <span class="item-label">Pilihan</span>
      <span
        v-if="resolutionNote(item)"
        class="item-note"
      >
        {{ resolutionNote(item) }}
      </span>
    </div>
    <div class="choice-list">
      <div
        v-for="choice in choicesOf(item)"
        :key="choice.key"
        class="choice-item"
        :class="{ 'is-correct': isCorrectChoice(item, choice.key) }"
      >
        <span class="choice-key">{{ choice.key }}.</span>
        <div class="choice-text">
          <QuestionHtml :html="choice.html" />
        </div>
        <span
          v-if="isCorrectChoice(item, choice.key)"
          class="choice-mark"
        >
          ✓
        </span>
      </div>
    </div>
  </template>

  <template v-else-if="item.type === 'TRUE_FALSE'">
    <div class="item-head">
      <span class="item-label">Pilihan</span>
      <span
        v-if="resolutionNote(item)"
        class="item-note"
      >
        {{ resolutionNote(item) }}
      </span>
    </div>
    <div class="tf-list">
      <span
        class="tf-option"
        :class="{ 'is-correct': trueFalseValue(item) === true }"
      >
        <span>Benar</span>
        <span
          v-if="trueFalseValue(item) === true"
          class="choice-mark"
        >
          ✓
        </span>
      </span>
      <span
        class="tf-option"
        :class="{ 'is-correct': trueFalseValue(item) === false }"
      >
        <span>Salah</span>
        <span
          v-if="trueFalseValue(item) === false"
          class="choice-mark"
        >
          ✓
        </span>
      </span>
    </div>
  </template>

  <template v-else-if="item.type === 'SHORT_ANSWER'">
    <div class="item-head">
      <span class="item-label">Kunci Jawaban</span>
      <span
        v-if="resolutionNote(item)"
        class="item-note"
      >
        {{ resolutionNote(item) }}
      </span>
    </div>
    <p v-if="item.resolution === 'BONUS_ALL'">Semua jawaban dianggap benar</p>
    <p v-else>{{ shortAnswerText(item) }}</p>
  </template>

  <template v-else>
    <div class="item-head">
      <span class="item-label">Pedoman Penilaian</span>
      <span
        v-if="resolutionNote(item)"
        class="item-note"
      >
        {{ resolutionNote(item) }}
      </span>
    </div>
    <p v-if="item.resolution === 'BONUS_ALL'">Semua jawaban dianggap benar</p>
    <QuestionHtml
      v-else-if="essayGuideOf(item)"
      :html="essayGuideOf(item)"
    />
    <p v-else>-</p>
  </template>
</template>

<style scoped src="./grading-recap-sheet.css" />
