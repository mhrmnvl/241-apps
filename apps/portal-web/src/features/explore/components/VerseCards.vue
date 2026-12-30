<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { ref } from 'vue'
import { VERSES } from '../data/readings'

const emit = defineEmits<{ done: [] }>()

const opened = ref<string[]>([])

function open(source: string) {
  if (opened.value.includes(source)) return
  opened.value = [...opened.value, source]
  if (opened.value.length === VERSES.length) emit('done')
}
</script>

<template>
  <article aria-labelledby="verses-title">
    <h3
      id="verses-title"
      class="tool-title"
    >
      Empat doa dari Al-Qur'an
    </h3>
    <ul class="verses">
      <li
        v-for="verse in VERSES"
        :key="verse.source"
        class="verse"
      >
        <p
          class="verse-arabic"
          lang="ar"
          dir="rtl"
        >
          {{ verse.arabic }}
        </p>
        <p
          v-if="opened.includes(verse.source)"
          class="verse-meaning"
          role="status"
        >
          {{ verse.meaning }}
        </p>
        <Button
          v-else
          type="button"
          variant="outline"
          class="justify-self-start"
          :aria-label="`Baca arti ${verse.source}`"
          @click="open(verse.source)"
        >
          Baca artinya
        </Button>
        <p class="verse-source">{{ verse.source }}</p>
      </li>
    </ul>
  </article>
</template>
