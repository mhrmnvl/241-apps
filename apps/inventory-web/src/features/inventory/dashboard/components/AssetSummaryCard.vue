<script setup lang="ts">
import { DashboardCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import type { AssetDashboardSummary } from '../types'

const props = defineProps<{
  data?: AssetDashboardSummary
  loading?: boolean
  error?: boolean
}>()

const isEmpty = computed(
  () =>
    !props.loading && !props.error && (!props.data || props.data.total === 0),
)
</script>

<template>
  <DashboardCard
    title="Ringkasan Aset"
    :loading="loading"
    :error="error"
    :empty="isEmpty"
    empty-text="Belum ada unit aset."
  >
    <div
      v-if="data"
      class="space-y-4"
    >
      <p class="text-2xl font-semibold tabular-nums">{{ data.total }} unit</p>
      <div
        v-if="data.byStatus.length > 0"
        class="space-y-2"
      >
        <p class="text-xs font-medium text-muted-foreground">Status</p>
        <ul class="space-y-1 text-sm">
          <li
            v-for="row in data.byStatus"
            :key="row.name"
            class="flex items-center justify-between gap-2"
          >
            <span>{{ row.name }}</span>
            <span class="font-medium tabular-nums">{{ row.total }}</span>
          </li>
        </ul>
      </div>
      <div
        v-if="data.byCondition.length > 0"
        class="space-y-2"
      >
        <p class="text-xs font-medium text-muted-foreground">Kondisi</p>
        <ul class="space-y-1 text-sm">
          <li
            v-for="row in data.byCondition"
            :key="row.name"
            class="flex items-center justify-between gap-2"
          >
            <span>{{ row.name }}</span>
            <span class="font-medium tabular-nums">{{ row.total }}</span>
          </li>
        </ul>
      </div>
    </div>
  </DashboardCard>
</template>
