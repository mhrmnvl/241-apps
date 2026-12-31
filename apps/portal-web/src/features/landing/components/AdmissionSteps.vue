<script setup lang="ts">
import { computed } from 'vue'
import type { PublicAdmission } from '../types'

const MOST_IN_ROW = 5

const props = defineProps<{ steps: PublicAdmission['steps'] }>()

const columns = computed(() => {
  const count = props.steps.length
  return count > MOST_IN_ROW ? Math.ceil(count / 2) : count
})

function isJoined(place: number): boolean {
  return place + 1 < props.steps.length && (place + 1) % columns.value !== 0
}
</script>

<template>
  <ol
    class="admission-steps"
    :style="{ '--step-columns': columns }"
  >
    <li
      v-for="(step, place) in steps"
      :key="place"
      class="admission-step"
      :class="{ 'admission-step--joined': isJoined(place) }"
    >
      <span
        class="admission-number"
        aria-hidden="true"
        >{{ place + 1 }}</span
      >
      <h3 class="admission-title">{{ step.title }}</h3>
      <p>{{ step.description }}</p>
    </li>
  </ol>
</template>
