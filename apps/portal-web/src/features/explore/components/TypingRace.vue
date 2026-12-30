<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { typingResult } from '../utils/typingResult'

const emit = defineEmits<{ done: [] }>()

const SENTENCES = [
  'Pagi ini kami membaca sebelum pelajaran dimulai.',
  'Rapikan sandalmu, lalu masuk dan ucapkan salam.',
  'Hujan turun, tetapi latihan hadrah tetap ramai.',
  'Buku yang dipinjam pekan lalu sudah kembali ke rak.',
]
const index = ref(0)
const typed = ref('')
const startedAt = ref(0)
const result = ref<ReturnType<typeof typingResult> | null>(null)
const sentence = computed(() => SENTENCES[index.value % SENTENCES.length] ?? '')

function letterClass(place: number): string {
  if (place >= typed.value.length) return ''
  return typed.value[place] === sentence.value[place]
    ? 'letter--right'
    : 'letter--wrong'
}

function type() {
  if (startedAt.value === 0) startedAt.value = Date.now()
  if (typed.value.length < sentence.value.length) return
  result.value = typingResult(
    sentence.value,
    typed.value,
    Date.now() - startedAt.value,
  )
  emit('done')
}

function next() {
  index.value += 1
  typed.value = ''
  startedAt.value = 0
  result.value = null
}
</script>

<template>
  <ToolCard title="Ketik cepat">
    <p
      id="typing-sentence"
      class="typing-sentence"
    >
      <span
        v-for="(letter, place) in sentence"
        :key="place"
        :class="letterClass(place)"
        >{{ letter }}</span
      >
    </p>
    <TextField
      v-model="typed"
      label="Ketik kalimat di atas"
      aria-describedby="typing-sentence"
      autocomplete="off"
      autocapitalize="off"
      autocorrect="off"
      spellcheck="false"
      :maxlength="sentence.length"
      :readonly="result !== null"
      @update:model-value="type"
      @paste.prevent
    />
    <p
      class="tool-lead"
      role="status"
    >
      {{
        result
          ? `${result.wordsPerMinute} kata per menit, ${result.accuracy}% tepat.`
          : 'Waktunya jalan sejak huruf pertama.'
      }}
    </p>
    <Button
      type="button"
      @click="next"
    >
      Kalimat lain
    </Button>
  </ToolCard>
</template>
