<script setup lang="ts">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import type { AttendanceRecapItem, AttendanceTrendPoint } from '../types'
import { createRecapColumns } from './attendanceRecapColumns'
import AttendanceSummaryCards from './AttendanceSummaryCards.vue'
import AttendanceTrendChart from './AttendanceTrendChart.vue'

const props = defineProps<{
  recapItems: AttendanceRecapItem[]
  classPercentage: number
  monthDelta: number | null
  recapLoading: boolean
  trendData: AttendanceTrendPoint[]
}>()

const recapColumns = createRecapColumns()
const search = ref('')
const page = ref(1)
const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

const filteredItems = computed(() => {
  const keyword = search.value.trim().toLocaleLowerCase('id')
  if (!keyword) return props.recapItems
  return props.recapItems.filter((item) =>
    (item.studentName ?? '').toLocaleLowerCase('id').includes(keyword),
  )
})

function changePageSize(size: number) {
  pageSize.value = size
  page.value = 1
}

watch(search, () => {
  page.value = 1
})
</script>

<template>
  <div class="space-y-4">
    <AttendanceSummaryCards
      :recap-items="recapItems"
      :class-percentage="classPercentage"
      :month-delta="monthDelta"
      :loading="recapLoading"
    />
    <AttendanceTrendChart :trend-data="trendData" />
    <DataTable
      mobile="cards"
      :columns="recapColumns"
      :data="filteredItems"
      :page="page"
      :page-size="pageSize"
      :is-loading="recapLoading"
      item-label="siswa"
      @update:page="page = $event"
      @update:page-size="changePageSize"
    >
      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-48"
          label="Cari nama siswa"
        />
      </template>
      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          label="Cari nama siswa"
          class="w-full"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          :message="
            search.trim()
              ? 'Tidak ada siswa yang cocok dengan pencarian.'
              : 'Belum ada data rekap kehadiran.'
          "
        />
      </template>
    </DataTable>
  </div>
</template>
