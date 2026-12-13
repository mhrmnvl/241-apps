<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { RouterLink } from 'vue-router'
import { formatPeriod } from '@/shared/money'
import { dashboardApi } from '../api/dashboardApi'
import DashboardCard from './DashboardCard.vue'

const query = useQuery({
  queryKey: ['dashboard', 'latest-payslip-period'],
  queryFn: dashboardApi.latestPayslipPeriod,
})
</script>

<template>
  <DashboardCard
    title="Slip Gaji Terbaru"
    :loading="query.isPending.value"
    :error="query.isError.value"
    :empty="query.data.value == null"
    empty-text="Belum ada slip gaji yang disetujui."
  >
    <p class="text-lg font-medium">
      {{
        query.data.value
          ? formatPeriod(query.data.value.year, query.data.value.month)
          : '-'
      }}
    </p>
    <RouterLink
      to="/payroll/my-payslip"
      class="text-primary underline"
    >
      Lihat slip gaji
    </RouterLink>
  </DashboardCard>
</template>
