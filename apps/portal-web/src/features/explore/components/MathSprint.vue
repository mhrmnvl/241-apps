<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { onBeforeUnmount, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { createSum } from '../utils/mentalMath'

const emit = defineEmits<{ done: [] }>()

const ROUND_SECONDS = 30

const secondsLeft = ref(0)
const score = ref(0)
const answered = ref(0)
const best = ref(0)
const hasPlayed = ref(false)
const feedback = ref('')
const sum = ref(createSum(0))
let timer: ReturnType<typeof setInterval> | undefined

function start() {
  clearInterval(timer)
  secondsLeft.value = ROUND_SECONDS
  score.value = 0
  answered.value = 0
  feedback.value = ''
  sum.value = createSum(0)
  timer = setInterval(tick, 1000)
}

function tick() {
  secondsLeft.value -= 1
  if (secondsLeft.value > 0) return
  clearInterval(timer)
  hasPlayed.value = true
  best.value = Math.max(best.value, score.value)
  emit('done')
}

function answer(choice: number) {
  const isRight = choice === sum.value.answer
  if (isRight) score.value += 1
  feedback.value = isRight
    ? 'Benar!'
    : `${sum.value.text} = ${sum.value.answer}`
  answered.value += 1
  sum.value = createSum(answered.value)
}

onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <ToolCard title="Hitung cepat">
    <template v-if="secondsLeft > 0">
      <p class="tool-lead">{{ secondsLeft }} detik lagi, {{ score }} benar</p>
      <p class="sum-text">{{ sum.text }}</p>
      <div class="sum-choices">
        <Button
          v-for="choice in sum.choices"
          :key="choice"
          variant="outline"
          type="button"
          @click="answer(choice)"
        >
          {{ choice }}
        </Button>
      </div>
      <p
        class="tool-note"
        role="status"
      >
        {{ feedback }}
      </p>
    </template>
    <template v-else>
      <p
        class="tool-lead"
        role="status"
      >
        <template v-if="hasPlayed">
          {{ score }} benar dari {{ answered }} soal. Terbaik hari ini
          {{ best }}.
        </template>
        <template v-else>
          Berapa soal yang bisa kamu jawab dalam {{ ROUND_SECONDS }} detik?
        </template>
      </p>
      <Button
        type="button"
        @click="start"
      >
        {{ hasPlayed ? 'Coba lagi' : 'Mulai' }}
      </Button>
    </template>
  </ToolCard>
</template>
