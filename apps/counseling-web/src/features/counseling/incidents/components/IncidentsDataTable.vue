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
import { ETHICS_SEVERITY_LABELS, INCIDENT_STATUS_LABELS } from '@/shared/labels'
import type {
  EthicsSeverity,
  Incident,
  IncidentKind,
  IncidentStatus,
} from '../types'
import IncidentsFilterControls from './IncidentsFilterControls.vue'

const props = defineProps<{
  kind: IncidentKind
  columns: TableColumn<Incident>[]
  incidents: Incident[]
  totalItems: number
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  rowClick: [row: Incident]
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const sort = defineModel<{ id: string; desc: boolean } | null>('sort', {
  required: true,
})
const search = defineModel<string>('search', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const severity = defineModel<EthicsSeverity | 'ALL'>('severity', {
  required: true,
})
const status = defineModel<IncidentStatus | 'ALL'>('status', { required: true })

const activeFilters = computed(() => [
  ...activeFilter('Kelas', classroomId, props.classrooms),
  ...activeFilter('Semester', semesterId, props.semesters),
  ...activeFilter('Tingkat', severity, ETHICS_SEVERITY_LABELS),
  ...activeFilter('Status', status, INCIDENT_STATUS_LABELS),
])
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="incidents"
    :total-items="totalItems"
    :page="page"
    :page-size="pageSize"
    :sort="sort"
    :is-loading="isLoading"
    :item-label="kind === 'TARDINESS' ? 'kesiangan' : 'pelanggaran'"
    :active-filters="activeFilters"
    @update:page="page = $event"
    @update:page-size="pageSize = $event"
    @update:sort="sort = $event"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <IncidentsFilterControls
        v-model:classroom-id="classroomId"
        v-model:semester-id="semesterId"
        v-model:severity="severity"
        v-model:status="status"
        :kind="kind"
        :classrooms="classrooms"
        :semesters="semesters"
      />
    </template>

    <template #search>
      <SearchInput
        v-model="search"
        label="Cari siswa, NIS, ringkasan"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          kind === 'TARDINESS'
            ? 'Belum ada catatan kesiangan siswa.'
            : 'Belum ada catatan pelanggaran siswa.'
        "
      />
    </template>
  </DataTable>
</template>
