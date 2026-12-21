<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed } from 'vue'
import type { LateDocumentCountsDto, LateDocumentMissingDate } from '../types'

const props = defineProps<{
  counts: LateDocumentCountsDto
  datesMissing: LateDocumentMissingDate[]
  yearName?: string | null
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
    className: 'text-warning',
  },
  {
    key: 'overdue',
    label: 'Lewat akhir semester awal',
    value: props.counts.overdue,
    className: 'text-destructive',
  },
  {
    key: 'complete',
    label: 'Sudah lengkap',
    value: props.counts.complete,
    className: 'text-success',
  },
])
</script>

<template>
  <Alert
    v-if="datesMissing.length"
    class="shrink-0"
  >
    <AlertDescription>{{ datesNotice }}</AlertDescription>
  </Alert>

  <Card
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">Ringkasan Berkas</CardTitle>
      <span
        v-if="yearName"
        class="text-control text-muted-foreground"
      >
        Tahun ajaran {{ yearName }}
      </span>
    </CardHeader>
    <CardContent variant="standard">
      <dl
        class="grid grid-cols-2 gap-4 lg:grid-cols-4"
        data-test="counts"
      >
        <div
          v-for="tile in tiles"
          :key="tile.key"
          :data-test="`count-${tile.key}`"
        >
          <dt class="text-[var(--text-label)] text-muted-foreground">
            {{ tile.label }}
          </dt>
          <dd
            class="mt-0.5 font-medium tabular-nums"
            :class="tile.className"
          >
            {{ tile.value }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
