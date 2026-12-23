<script setup lang="ts">
import { DashboardCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'

const props = defineProps<{
  count?: number
  loading?: boolean
  error?: boolean
}>()

const isEmpty = computed(
  () => !props.loading && !props.error && props.count === undefined,
)
</script>

<template>
  <DashboardCard
    title="Persetujuan Menunggu Saya"
    :loading="loading"
    :error="error"
    :empty="isEmpty"
  >
    <div
      v-if="count !== undefined"
      class="space-y-2"
    >
      <p class="text-2xl font-semibold tabular-nums">{{ count }}</p>
      <RouterLink
        to="/approvals"
        class="inline-block text-sm font-medium text-primary hover:underline"
      >
        Buka daftar persetujuan
      </RouterLink>
    </div>
  </DashboardCard>
</template>
