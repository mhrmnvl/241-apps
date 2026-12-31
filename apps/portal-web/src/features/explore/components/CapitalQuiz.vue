<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { PROVINCES } from '../data/provinces'
import { capitalQuestion } from '../utils/capitalQuiz'

const emit = defineEmits<{ done: [] }>()

const STREAK_FOR_STAMP = 5
const turn = ref(Math.floor(Math.random() * PROVINCES.length))
const chosen = ref('')
const streak = ref(0)
const question = computed(() => capitalQuestion(turn.value))
const isRight = computed(() => chosen.value === question.value.answer)

function choose(city: string) {
  if (chosen.value) return
  chosen.value = city
  streak.value = isRight.value ? streak.value + 1 : 0
  if (streak.value === STREAK_FOR_STAMP) emit('done')
}

function next() {
  chosen.value = ''
  turn.value += 1
}

function variantOf(city: string) {
  if (!chosen.value) return 'outline'
  if (city === question.value.answer) return 'default'
  return city === chosen.value ? 'destructive' : 'outline'
}
</script>

<template>
  <ToolCard title="Ibu kota mana?">
    <p class="tool-lead">Benar beruntun: {{ streak }}</p>
    <p class="sum-text capital-name">{{ question.province }}</p>
    <div class="capital-choices">
      <Button
        v-for="city in question.choices"
        :key="city"
        type="button"
        class="landing-option"
        :class="{ 'landing-right': chosen && city === question.answer }"
        :variant="variantOf(city)"
        :aria-disabled="chosen !== ''"
        @click="choose(city)"
      >
        {{ city }}
      </Button>
    </div>
    <p
      class="tool-note"
      role="status"
    >
      <template v-if="chosen">
        {{ isRight ? 'Benar!' : `Jawabannya ${question.answer}.` }}
      </template>
    </p>
    <Button
      type="button"
      @click="next"
    >
      {{ chosen ? 'Provinsi berikutnya' : 'Lewati' }}
    </Button>
  </ToolCard>
</template>
