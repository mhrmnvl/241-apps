<script setup lang="ts">
import { DashboardCard } from '@mts241alikhlash/ui'
import { useQuery } from '@tanstack/vue-query'
import { RouterLink } from 'vue-router'
import { dashboardApi } from '../api/dashboardApi'
import { queryKeys } from '@/shared/queryKeys'

const query = useQuery({
  queryKey: queryKeys.pendingLeaves,
  queryFn: dashboardApi.pendingLeaves,
})
</script>

<template>
  <DashboardCard
    title="Cuti Menunggu Persetujuan"
    :loading="query.isPending.value"
    :error="query.isError.value"
  >
    <p class="text-2xl font-semibold">
      {{ query.data.value?.total }}
    </p>
    <RouterLink
      to="/attendance/leave-approvals"
      class="text-primary underline"
    >
      Buka persetujuan cuti
    </RouterLink>
  </DashboardCard>
</template>
