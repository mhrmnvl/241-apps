<script setup lang="ts">
import { DashboardCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import type { LoanDashboardSummary } from '../types'

const props = defineProps<{
  data?: LoanDashboardSummary
  loading?: boolean
  error?: boolean
}>()

const isEmpty = computed(() => !props.loading && !props.error && !props.data)
</script>

<template>
  <DashboardCard
    title="Peminjaman"
    :loading="loading"
    :error="error"
    :empty="isEmpty"
  >
    <dl
      v-if="data"
      class="grid grid-cols-2 gap-4"
    >
      <div>
        <dt class="text-xs text-muted-foreground">Sedang dipinjam</dt>
        <dd class="mt-1 text-2xl font-semibold tabular-nums">
          {{ data.active }}
        </dd>
      </div>
      <div>
        <dt class="text-xs text-muted-foreground">Terlambat</dt>
        <dd
          class="mt-1 text-2xl font-semibold tabular-nums"
          :class="data.overdue > 0 ? 'text-destructive' : ''"
        >
          {{ data.overdue }}
        </dd>
      </div>
    </dl>
  </DashboardCard>
</template>
