<script setup lang="ts">
import { computed } from 'vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { DashboardSummary } from '../types'

const props = defineProps<{
  summary: DashboardSummary
}>()

const kpiCards = computed(() => [
  {
    key: 'issued',
    label: 'Surat Keluar Terbit',
    value: props.summary.outgoingIssuedCount,
    hint: null as string | null,
    tone: 'text-foreground',
  },
  {
    key: 'draft',
    label: 'Draf Aktif',
    value: props.summary.outgoingDraftCount,
    hint: `${props.summary.outgoingReservedCount} nomor dipesan`,
    tone: 'text-foreground',
  },
  {
    key: 'incoming',
    label: 'Surat Masuk',
    value: props.summary.incomingCount,
    hint: null as string | null,
    tone: 'text-foreground',
  },
  {
    key: 'pending-disposition',
    label: 'Disposisi Menunggu',
    value: props.summary.pendingDispositionCount,
    hint: null as string | null,
    tone:
      props.summary.pendingDispositionCount > 0
        ? 'text-warning'
        : 'text-foreground',
  },
])
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
    <Card
      v-for="item in kpiCards"
      :key="item.key"
      gap="none"
      class="shadow-none"
      :data-testid="`dashboard-kpi-${item.key}`"
    >
      <CardHeader standard>
        <CardTitle size="md">{{ item.label }}</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-1"
      >
        <p
          class="text-2xl font-semibold tabular-nums"
          :class="item.tone"
        >
          {{ item.value }}
        </p>
        <p
          v-if="item.hint"
          class="text-control text-muted-foreground tabular-nums"
        >
          {{ item.hint }}
        </p>
      </CardContent>
    </Card>
  </div>
</template>
