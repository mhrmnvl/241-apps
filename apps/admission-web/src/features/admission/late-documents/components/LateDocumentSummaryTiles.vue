<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { computed } from 'vue'
import type { LateDocumentCountsDto, LateDocumentMissingDate } from '../types'

const props = defineProps<{
  counts: LateDocumentCountsDto
  datesMissing: LateDocumentMissingDate[]
}>()

const datesNotice = computed(() => {
  const start = props.datesMissing.includes('start')
  const end = props.datesMissing.includes('end')
  if (start && end) {
    return 'Tanggal awal dan akhir semester belum diisi di Akademik, penanda warna belum tersedia.'
  }
  return start
    ? 'Tanggal awal semester belum diisi di Akademik, penanda warna belum tersedia.'
    : 'Tanggal akhir semester belum diisi di Akademik, penanda merah belum tersedia.'
})

const tiles = computed(() => [
  {
    key: 'onTime',
    label: 'Belum jatuh tempo',
    value: props.counts.onTime,
    className: '',
  },
  {
    key: 'late',
    label: 'Lewat batas jenis berkas',
    value: props.counts.late,
    className: 'border-warning/30 bg-warning/10',
  },
  {
    key: 'overdue',
    label: 'Lewat akhir semester awal',
    value: props.counts.overdue,
    className: 'border-destructive/30 bg-destructive/10',
  },
  {
    key: 'complete',
    label: 'Sudah lengkap',
    value: props.counts.complete,
    className: 'border-success/30 bg-success/10',
  },
])
</script>

<template>
  <Alert v-if="datesMissing.length">
    <AlertDescription>{{ datesNotice }}</AlertDescription>
  </Alert>

  <div
    class="grid grid-cols-2 gap-3 lg:grid-cols-4"
    data-test="counts"
  >
    <div
      v-for="tile in tiles"
      :key="tile.key"
      :data-test="`count-${tile.key}`"
      class="rounded-lg border p-3"
      :class="tile.className"
    >
      <p class="text-2xl font-medium">{{ tile.value }}</p>
      <p class="text-xs text-muted-foreground">{{ tile.label }}</p>
    </div>
  </div>
</template>
