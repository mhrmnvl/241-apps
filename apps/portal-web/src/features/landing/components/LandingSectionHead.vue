<script setup lang="ts">
import SampleNote from './SampleNote.vue'

withDefaults(
  defineProps<{
    id: string
    title: string
    lead?: string
    isSample?: boolean
  }>(),
  { lead: '', isSample: false },
)
</script>

<template>
  <div class="section-head">
    <h2
      :id="id"
      class="landing-heading"
    >
      {{ title }}
    </h2>
    <p
      v-if="lead"
      class="section-lead"
    >
      {{ lead }}
    </p>
    <SampleNote v-if="isSample" />
  </div>
</template>
