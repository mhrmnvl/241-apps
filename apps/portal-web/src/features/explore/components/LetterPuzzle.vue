<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { HIDDEN_WORDS } from '../data/words'
import { scramble } from '../utils/wordScramble'

const emit = defineEmits<{ done: [] }>()

const SOLVED_FOR_STAMP = 3
const index = ref(0)
const picked = ref<number[]>([])
const solved = ref(0)

const current = computed(
  () =>
    HIDDEN_WORDS[index.value % HIDDEN_WORDS.length] ?? { word: '', hint: '' },
)
const letters = computed(() => scramble(current.value.word))
const attempt = computed(() =>
  picked.value.map((place) => letters.value[place]).join(''),
)
const isComplete = computed(() => attempt.value.length === letters.value.length)
const isRight = computed(() => attempt.value === current.value.word)

function pick(place: number) {
  if (picked.value.includes(place)) return
  picked.value = [...picked.value, place]
  if (!isComplete.value || !isRight.value) return
  solved.value += 1
  if (solved.value === SOLVED_FOR_STAMP) emit('done')
}

function next() {
  picked.value = []
  index.value += 1
}
</script>

<template>
  <ToolCard title="Susun kata">
    <p class="tool-lead">{{ current.hint }}</p>
    <p
      class="letters-attempt"
      role="status"
      :aria-label="attempt ? `Susunanmu ${attempt}` : 'Belum ada huruf'"
    >
      <span
        v-for="(_, place) in letters"
        :key="place"
        class="letter-slot"
        >{{ attempt[place] ?? '' }}</span
      >
    </p>
    <div class="letters">
      <button
        v-for="(letter, place) in letters"
        :key="place"
        type="button"
        class="letter"
        :disabled="picked.includes(place)"
        @click="pick(place)"
      >
        {{ letter }}
      </button>
    </div>
    <p
      class="tool-note"
      role="status"
    >
      <template v-if="isComplete">
        {{ isRight ? 'Tepat!' : 'Belum tepat. Hapus lalu coba lagi.' }}
      </template>
    </p>
    <div class="tool-actions">
      <Button
        type="button"
        :disabled="picked.length === 0 || (isComplete && isRight)"
        @click="picked = picked.slice(0, -1)"
      >
        Hapus huruf
      </Button>
      <Button
        type="button"
        @click="next"
      >
        {{ isComplete && isRight ? 'Kata berikutnya' : 'Lewati' }}
      </Button>
    </div>
  </ToolCard>
</template>
