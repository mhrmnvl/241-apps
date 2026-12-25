<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { buildOfflineScheduleColumns } from '../components/offlineScoreColumns'
import { useOfflineSchedules } from '../composables/useOfflineSchedules'
import { OFFLINE_SCORES_PATH, type OfflineSchedule } from '../types'

const router = useRouter()
const { schedules, loading, listError, refresh } = useOfflineSchedules()
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

const open = (schedule: OfflineSchedule) =>
  void router.push(`${OFFLINE_SCORES_PATH}/${schedule.scheduleId}`)

const columns = buildOfflineScheduleColumns({ onOpen: open })

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}
</script>

<template>
  <PageCard title="Nilai Offline">
    <ServiceUnavailable
      v-if="listError"
      :message="listError"
      :retry="() => void refresh()"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="columns"
      :data="schedules"
      :page="page"
      :page-size="pageSize"
      :is-loading="loading"
      item-label="ujian"
      @row-click="open"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #empty>
        <DataTableEmpty message="Belum ada ujian offline untuk dinilai." />
      </template>
    </DataTable>
  </PageCard>
</template>
