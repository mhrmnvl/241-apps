<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { SENT_BEFORE_ABSENT_WARNING, type OfflineRosterRow } from '../types'

defineProps<{
  summary: { label: string; value: string }[]
  absentSentRows: OfflineRosterRow[]
  canWrite: boolean
  blockingCount: number
  blockingNames: string
  loading: boolean
  pending: boolean
  downloading: boolean
  pasteSummary: string
  publishResult: string
  lastError: string
}>()

const emit = defineEmits<{
  openImport: []
  download: []
}>()
</script>

<template>
  <dl
    v-if="summary.length > 0"
    data-test="summary"
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
  >
    <div
      v-for="item in summary"
      :key="item.label"
      class="flex flex-col gap-0.5"
    >
      <dt class="text-control text-muted-foreground">
        {{ item.label }}
      </dt>
      <dd class="text-control font-medium">{{ item.value }}</dd>
    </div>
  </dl>

  <div
    v-if="absentSentRows.length > 0"
    data-test="sent-absent-warning"
    class="rounded-md border border-warning/30 bg-warning-soft px-4 py-2 text-control text-warning"
    role="alert"
  >
    <p>{{ SENT_BEFORE_ABSENT_WARNING }}:</p>
    <p class="font-medium">
      {{ absentSentRows.map((item) => item.name ?? '-').join(', ') }}
    </p>
  </div>

  <p
    v-if="canWrite && blockingCount > 0"
    data-test="publish-blocked"
    class="text-control text-destructive"
  >
    Perbaiki nilai yang ditandai sebelum mengirim: {{ blockingNames }}.
  </p>

  <div class="flex flex-wrap items-center gap-2">
    <Button
      v-if="canWrite"
      variant="outline"
      :disabled="loading || pending"
      @click="emit('openImport')"
    >
      Impor nilai
    </Button>
    <Button
      variant="outline"
      :disabled="downloading"
      @click="emit('download')"
    >
      Unduh lembar nilai (.xlsx)
    </Button>
  </div>

  <p
    data-test="paste-summary"
    class="text-control text-muted-foreground empty:hidden"
    role="status"
    v-text="pasteSummary"
  />
  <p
    data-test="publish-result"
    class="text-control empty:hidden"
    role="status"
    v-text="publishResult"
  />
  <p
    class="sr-only"
    aria-live="assertive"
    v-text="lastError"
  />
</template>
