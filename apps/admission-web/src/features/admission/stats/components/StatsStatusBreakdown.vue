<script setup lang="ts">
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { STATUS_LABELS } from '../../shared/constants'
import type { AdmissionStatus } from '../../shared/types'

const props = defineProps<{
  byStatus: Record<string, number>
}>()

const STATUS_ORDER: AdmissionStatus[] = [
  'DRAFT',
  'SUBMITTED',
  'REVISION_NEEDED',
  'VERIFIED',
  'ACCEPTED',
  'ENROLLING',
  'REJECTED',
  'ENROLLED',
]

const ATTENTION = new Set<AdmissionStatus>([
  'SUBMITTED',
  'VERIFIED',
  'ACCEPTED',
])

const maxCount = computed(() =>
  Math.max(...STATUS_ORDER.map((status) => props.byStatus[status] ?? 0), 1),
)

function widthOf(status: AdmissionStatus): string {
  const count = props.byStatus[status] ?? 0
  return `${Math.round((count / maxCount.value) * 100)}%`
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Distribusi Status Pendaftaran</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <RouterLink
        v-for="status in STATUS_ORDER"
        :key="status"
        :to="`/admin/applicants?status=${status}`"
        class="block space-y-1 rounded-md p-1 transition-colors hover:bg-muted/40"
      >
        <div class="flex items-center justify-between text-control">
          <span class="font-medium">{{ STATUS_LABELS[status] }}</span>
          <span class="text-muted-foreground">
            {{ byStatus[status] ?? 0 }}
          </span>
        </div>
        <div class="h-2 w-full overflow-hidden rounded-full bg-muted">
          <div
            class="h-full rounded-full transition-all"
            :class="ATTENTION.has(status) ? 'bg-warning' : 'bg-primary'"
            :style="{ width: widthOf(status) }"
          />
        </div>
      </RouterLink>
    </CardContent>
  </Card>
</template>
