<script setup lang="ts">
import type { ReportCardSummaryDto } from '../types'

defineProps<{
  summary: ReportCardSummaryDto | null
}>()
</script>

<template>
  <dl
    v-if="
      summary &&
      summary.published > 0 &&
      summary.averageScore !== null &&
      summary.averageScore !== undefined
    "
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Rata-rata</dt>
      <dd class="font-medium">
        {{ summary.averageScore.toFixed(2) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Rapor Terbit</dt>
      <dd class="font-medium">{{ summary.published }}</dd>
    </div>
  </dl>
</template>
