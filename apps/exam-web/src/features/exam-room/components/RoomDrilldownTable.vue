<script setup lang="ts">
import { computed } from 'vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import type { ExamEvent } from '@/features/exam-event/types'
import type {
  DayGroup,
  SubjectGroup,
} from '@/features/exam-shared/reportHierarchy'
import type { DRILL_ALL } from '../composables/roomDrilldownHelpers'
import RoomDrilldownEventTable from './RoomDrilldownEventTable.vue'
import {
  buildMonitorDayColumns,
  buildMonitorSubjectColumns,
} from './roomHierarchyColumns'

defineProps<{
  level: 'event' | 'day' | 'subject'
  events: ExamEvent[]
  days: DayGroup[]
  subjects: SubjectGroup[]
  loading: boolean
  page: number
  pageSize: number
  search: string
  semesterId: string
  eventStatusFilter: typeof DRILL_ALL | ExamEvent['status']
}>()

const emit = defineEmits<{
  openEvent: [event: ExamEvent]
  openDay: [day: DayGroup]
  openSubject: [subject: SubjectGroup]
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:search': [value: string]
  'update:semesterId': [value: string]
  'update:eventStatusFilter': [value: typeof DRILL_ALL | ExamEvent['status']]
}>()

const dayColumns = computed(() =>
  buildMonitorDayColumns({ onOpen: (day) => emit('openDay', day) }),
)
const subjectColumns = computed(() =>
  buildMonitorSubjectColumns({
    onOpen: (subject) => emit('openSubject', subject),
  }),
)

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <RoomDrilldownEventTable
    v-if="level === 'event'"
    :events="events"
    :loading="loading"
    :page="page"
    :page-size="pageSize"
    :search="search"
    :semester-id="semesterId"
    :event-status-filter="eventStatusFilter"
    @open-event="emit('openEvent', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:search="emit('update:search', $event)"
    @update:semester-id="emit('update:semesterId', $event)"
    @update:event-status-filter="emit('update:eventStatusFilter', $event)"
  />

  <DataTable
    v-else-if="level === 'day'"
    mobile="cards"
    :columns="dayColumns"
    :data="days"
    :page="page"
    :page-size="pageSize"
    :hide-pagination="days.length <= 50"
    :is-loading="loading"
    item-label="hari"
    @row-click="emit('openDay', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #header-right>
      <SearchInput
        :model-value="search"
        class="sm:w-48"
        label="Cari tanggal"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        label="Cari tanggal"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #empty>
      <DataTableEmpty message="Belum ada jadwal ruangan pada periode ini." />
    </template>
  </DataTable>

  <DataTable
    v-else
    mobile="cards"
    :columns="subjectColumns"
    :data="subjects"
    :page="page"
    :page-size="pageSize"
    :hide-pagination="subjects.length <= 50"
    :is-loading="loading"
    item-label="mapel"
    @row-click="emit('openSubject', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #header-right>
      <SearchInput
        :model-value="search"
        class="sm:w-48"
        label="Cari mata pelajaran"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        label="Cari mata pelajaran"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>
    <template #empty>
      <DataTableEmpty message="Tidak ada mata pelajaran pada hari ini." />
    </template>
  </DataTable>
</template>
