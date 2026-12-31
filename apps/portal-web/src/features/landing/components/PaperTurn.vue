<script setup lang="ts">
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'

defineProps<{ noun: string; total: number }>()

const emit = defineEmits<{ move: [step: number] }>()
</script>

<template>
  <div
    v-if="total > 1"
    class="paper-turn"
  >
    <Button
      size="icon"
      class="marker-icon"
      type="button"
      :aria-label="`${noun} sebelumnya`"
      @click="emit('move', -1)"
    >
      <ChevronLeft aria-hidden="true" />
    </Button>
    <Button
      size="icon"
      class="marker-icon"
      type="button"
      :aria-label="`${noun} berikutnya`"
      @click="emit('move', 1)"
    >
      <ChevronRight aria-hidden="true" />
    </Button>
  </div>
</template>
