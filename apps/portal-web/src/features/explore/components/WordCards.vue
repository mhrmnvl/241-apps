<script setup lang="ts">
import { Volume2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { useSpeech } from '@/shared/composables/useSpeech'
import { toggled } from '@/shared/utils/toggled'
import { WORDS } from '../data/words'

const emit = defineEmits<{ done: [] }>()

const OPEN_FOR_STAMP = 6
const { languages, speak } = useSpeech()
const opened = ref<string[]>([])

function toggle(word: string) {
  opened.value = toggled(opened.value, word)
  if (opened.value.length === OPEN_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard
    title="Satu benda, tiga bahasa"
    class="tool--wide"
  >
    <p class="tool-lead">Tebak dulu, baru buka kartunya.</p>
    <ul class="words">
      <li
        v-for="word in WORDS"
        :key="word.indonesian"
        class="word"
        :class="{ 'word--open': opened.includes(word.indonesian) }"
      >
        <button
          type="button"
          class="word-card"
          :aria-expanded="opened.includes(word.indonesian)"
          @click="toggle(word.indonesian)"
        >
          <span class="word-main">{{ word.indonesian }}</span>
          <template v-if="opened.includes(word.indonesian)">
            <span
              class="word-arabic"
              lang="ar"
              dir="rtl"
              >{{ word.arabic }}</span
            >
            <span lang="en">{{ word.english }}</span>
          </template>
        </button>
        <Button
          v-if="opened.includes(word.indonesian) && languages.includes('ar')"
          variant="ghost"
          size="icon"
          class="absolute top-0 right-0"
          type="button"
          :aria-label="`Dengarkan ${word.indonesian} dalam bahasa Arab`"
          @click="speak(word.arabic, 'ar-SA')"
        >
          <Volume2 aria-hidden="true" />
        </Button>
      </li>
    </ul>
  </ToolCard>
</template>
