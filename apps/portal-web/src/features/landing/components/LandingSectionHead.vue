<script setup lang="ts">
withDefaults(
  defineProps<{
    id: string
    title: string
    lead?: string
  }>(),
  { lead: '' },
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
  </div>
</template>
