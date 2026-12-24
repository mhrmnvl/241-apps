<script setup lang="ts">
import { DashboardCard } from '@mts241alikhlash/ui'
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { useQuery } from '@tanstack/vue-query'
import { DAY_STATUS_LABEL } from '@/shared/presenceLabels'
import { dashboardApi } from '../api/dashboardApi'
import { queryKeys } from '@/shared/queryKeys'

const query = useQuery({
  queryKey: queryKeys.me,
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
      Masuk {{ formatTime(query.data.value?.today?.clockIn ?? null) }} · Pulang
      {{ formatTime(query.data.value?.today?.clockOut ?? null) }}
    </p>
  </DashboardCard>
</template>
