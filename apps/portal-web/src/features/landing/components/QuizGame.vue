<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { QUIZ_QUESTIONS } from '../data/quizQuestions'

const index = ref(0)
const picked = ref<string | null>(null)
const score = ref(0)

const current = computed(() => QUIZ_QUESTIONS[index.value])
const isRight = computed(() => picked.value === current.value?.answer)

function pick(choice: string) {
  if (picked.value !== null) return
  picked.value = choice
  if (isRight.value) score.value += 1
}

function next() {
  picked.value = null
  index.value += 1
}

function restart() {
  index.value = 0
  picked.value = null
  score.value = 0
}

function variantOf(choice: string) {
  if (picked.value === null) return 'outline'
  if (choice === current.value?.answer) return 'default'
  return choice === picked.value ? 'destructive' : 'outline'
}
</script>

<template>
  <ToolCard title="Kuis kilat">
    <template v-if="current">
      <p class="game-state">
        Pertanyaan {{ index + 1 }} dari {{ QUIZ_QUESTIONS.length }}
      </p>
      <p class="quiz-question">{{ current.question }}</p>
      <div class="quiz-choices">
        <Button
          v-for="choice in current.choices"
          :key="choice"
          type="button"
          class="landing-option"
          :class="{
            'landing-right': picked !== null && choice === current.answer,
          }"
          :variant="variantOf(choice)"
          :aria-disabled="picked !== null"
          @click="pick(choice)"
        >
          {{ choice }}
        </Button>
      </div>
      <div
        class="quiz-result"
        role="status"
      >
        <template v-if="picked !== null">
          <p>
            <strong>
              {{
                isRight
                  ? 'Benar!'
                  : `Belum tepat. Jawabannya ${current.answer}.`
              }}
            </strong>
            {{ current.explanation }}
          </p>
        </template>
      </div>
      <Button
        v-if="picked !== null"
        type="button"
        @click="next"
      >
        {{ index + 1 < QUIZ_QUESTIONS.length ? 'Berikutnya' : 'Lihat nilai' }}
      </Button>
    </template>
    <div
      v-else
      class="quiz-result"
      role="status"
    >
      <p class="quiz-score">{{ score }} dari {{ QUIZ_QUESTIONS.length }}</p>
      <p>
        {{
          score === QUIZ_QUESTIONS.length
            ? 'Benar semua. Masyaallah!'
            : 'Coba lagi, pasti lebih banyak yang benar.'
        }}
      </p>
      <Button
        type="button"
        @click="restart"
      >
        Main lagi
      </Button>
    </div>
  </ToolCard>
</template>
