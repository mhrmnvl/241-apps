<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { formatJakartaTime } from '@/shared/date'
import { DAY_STATUS_LABEL } from '@/shared/presenceLabels'
import { dashboardApi } from '../api/dashboardApi'
import DashboardCard from './DashboardCard.vue'

const query = useQuery({
  queryKey: ['dashboard', 'me'],
  queryFn: dashboardApi.mine,
})
</script>

<template>
  <DashboardCard
    title="Presensi Saya Hari Ini"
    :loading="query.isPending.value"
    :error="query.isError.value"
    :empty="query.data.value?.today == null"
    empty-text="Belum ada catatan presensi hari ini."
  >
    <p class="text-lg font-medium">
      {{
        query.data.value?.today
          ? (DAY_STATUS_LABEL[query.data.value.today.status] ??
            query.data.value.today.status)
          : '-'
      }}
    </p>
    <p class="text-muted-foreground">
      Masuk {{ formatJakartaTime(query.data.value?.today?.clockIn ?? null) }} ·
      Pulang {{ formatJakartaTime(query.data.value?.today?.clockOut ?? null) }}
    </p>
  </DashboardCard>
</template>
