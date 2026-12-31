<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, nextTick, ref } from 'vue'
import { openingOf } from '../utils/openingOf'

const props = defineProps<{ text: string }>()

const isOpen = ref(false)
const opening = computed(() => openingOf(props.text))

async function toggle({ currentTarget }: MouseEvent) {
  isOpen.value = !isOpen.value
  await nextTick()
  if (currentTarget instanceof Element && !isOpen.value) {
    currentTarget.scrollIntoView({ block: 'nearest' })
  }
}
</script>

<template>
  <p class="long-text">{{ isOpen ? text : opening }}</p>
  <Button
    v-if="opening !== text"
    variant="link"
    type="button"
    class="long-text-more"
    :aria-expanded="isOpen"
    @click="toggle"
  >
    {{ isOpen ? 'Tutup lagi' : 'Baca selengkapnya' }}
  </Button>
</template>
