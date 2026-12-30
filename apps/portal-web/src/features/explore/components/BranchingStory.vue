<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { STORY, STORY_START } from '../data/branchingStory'

const emit = defineEmits<{ done: [] }>()

const ENDINGS_FOR_STAMP = 2
const ENDINGS = STORY.filter(({ choices }) => choices.length === 0)
const pageId = ref(STORY_START)
const found = ref<string[]>([])
const page = computed(() => STORY.find(({ id }) => id === pageId.value))

function choose(to: string) {
  pageId.value = to
  const isNewEnding =
    ENDINGS.some(({ id }) => id === to) && !found.value.includes(to)
  if (!isNewEnding) return
  found.value.push(to)
  if (found.value.length === ENDINGS_FOR_STAMP) emit('done')
}
</script>

<template>
  <ToolCard
    title="Dompet di pinggir lapangan"
    class="tool--wide"
  >
    <p
      class="story-text"
      role="status"
    >
      {{ page?.text }}
    </p>
    <div class="tool-actions">
      <Button
        v-for="choice in page?.choices"
        :key="choice.to"
        variant="outline"
        class="landing-option"
        type="button"
        @click="choose(choice.to)"
      >
        {{ choice.label }}
      </Button>
      <Button
        v-if="page?.choices.length === 0"
        type="button"
        @click="choose(STORY_START)"
      >
        Baca dari awal
      </Button>
    </div>
    <p class="tool-note">
      {{ found.length }} dari {{ ENDINGS.length }} akhir cerita ditemukan.
    </p>
  </ToolCard>
</template>
