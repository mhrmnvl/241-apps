<script setup lang="ts">
import { computed } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
} from '@mts241alikhlash/ui'
import type {
  ClassroomRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_STATUS_LABELS,
} from '@/shared/labels'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type { GatePass, GatePassDirection, GatePassStatus } from '../types'
import GatePassesFilterControls from './GatePassesFilterControls.vue'

const props = defineProps<{
  columns: TableColumn<GatePass>[]
  gatePasses: GatePass[]
  totalItems: number
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<{ id: string; desc: boolean } | null>('sort', {
  required: true,
})
const search = defineModel<string>('search', { required: true })
const direction = defineModel<GatePassDirection | 'ALL'>('direction', {
  required: true,
})
const status = defineModel<GatePassStatus | 'ALL'>('status', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const passDate = defineModel<string>('passDate', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Jenis izin', direction, GATE_PASS_DIRECTION_LABELS),
  ...activeFilter('Status', status, GATE_PASS_STATUS_LABELS),
  ...activeFilter('Kelas', classroomId, props.classrooms),
  ...activeFilter('Semester', semesterId, props.semesters),
  ...activeFilter('Tanggal izin', passDate, formatDate, ''),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="gatePasses"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    :is-loading="isLoading"
    item-label="izin keluar-masuk"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
  >
    <template #filters>
      <GatePassesFilterControls
        v-model:direction="direction"
        v-model:status="status"
        v-model:classroom-id="classroomId"
        v-model:semester-id="semesterId"
        v-model:pass-date="passDate"
        :classrooms="classrooms"
        :semesters="semesters"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari no. izin, siswa, alasan"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada catatan izin keluar-masuk siswa." />
    </template>
  </DataTable>
</template>
