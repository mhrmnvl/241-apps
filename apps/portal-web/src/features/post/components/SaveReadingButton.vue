<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Bookmark, BookmarkCheck } from '@lucide/vue'
import { useSavedReadings } from '../composables/useSavedReadings'

defineProps<{ path: string; title: string }>()

const { isSaved, toggle } = useSavedReadings()
</script>

<template>
  <Button
    variant="outline"
    :aria-pressed="isSaved(path)"
    @click="toggle(path, title)"
  >
    <BookmarkCheck v-if="isSaved(path)" />
    <Bookmark v-else />
    {{ isSaved(path) ? 'Tersimpan' : 'Simpan bacaan' }}
  </Button>
</template>
