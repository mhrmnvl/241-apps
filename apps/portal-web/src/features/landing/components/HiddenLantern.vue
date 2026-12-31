<script setup lang="ts">
import { computed } from 'vue'
import { useLanterns } from '../composables/useLanterns'

const props = defineProps<{ id: string }>()

const { found, pick } = useLanterns()
const isFound = computed(() => found.value.includes(props.id))
</script>

<template>
  <button
    type="button"
    class="lantern"
    :class="[`lantern--${id}`, { 'lantern--found': isFound }]"
    :aria-label="isFound ? 'Lentera, sudah ketemu' : 'Lentera tersembunyi'"
    @click="pick(id)"
  >
    <svg
      viewBox="0 0 44 50"
      aria-hidden="true"
    >
      <path
        d="M14 16 L30 16 C35 24 35 34 31 42 L13 42 C9 34 9 24 14 16 Z"
        class="lantern-glass"
      />
      <path d="M12 16 L22 8 L32 16 M22 8 C22 5 22 3 22 1 M9 43 L35 43" />
      <path
        d="M22 34 C17 32 20 27 22 23 C25 27 27 32 22 34 Z"
        class="lantern-flame"
      />
    </svg>
  </button>
</template>
