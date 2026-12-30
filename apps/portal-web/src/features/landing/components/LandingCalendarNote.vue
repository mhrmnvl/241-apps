<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ days: (string | null)[]; selected: string }>()

const span = computed(() => {
  const filled = props.days.length % 7
  const column = props.days.indexOf(props.selected) - props.days.length + filled
  if (filled === 0 || filled > 5 || column < 0) return null
  return {
    '--note-from': `${((column + 0.5) / 7) * 100}%`,
    '--note-to': `${(filled / 7) * 100}%`,
  }
})
</script>

<template>
  <div
    v-if="span"
    class="calendar-note"
    :style="span"
    aria-hidden="true"
  >
    <svg
      class="calendar-note-line"
      viewBox="0 0 100 100"
      preserveAspectRatio="none"
    >
      <path d="M100 5 C80 85 40 100 0 55" />
    </svg>
    <svg
      class="calendar-note-tip"
      viewBox="0 0 24 26"
    >
      <path d="M21 3 L3 10 L16 23" />
    </svg>
    <span class="marker-note">tanggal ini</span>
  </div>
</template>
