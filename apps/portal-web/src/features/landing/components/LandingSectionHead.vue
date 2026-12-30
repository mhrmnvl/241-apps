<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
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
    <p
      v-if="isSample"
      class="sample-note"
    >
      <Badge variant="default">Contoh</Badge>
      Belum data resmi madrasah.
    </p>
  </div>
</template>
