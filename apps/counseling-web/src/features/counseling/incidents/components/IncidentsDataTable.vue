<script setup lang="ts">
import { ref } from 'vue'
import { Filter } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  ClassroomRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import CounselingFilterDialog from '@/shared/components/CounselingFilterDialog.vue'
import type { TableColumn } from '@/shared/table'
import type {
  EthicsSeverity,
  Incident,
  IncidentKind,
  IncidentStatus,
} from '../types'
import IncidentsFilterControls from './IncidentsFilterControls.vue'

defineProps<{
  kind: IncidentKind
  columns: TableColumn<Incident>[]
  incidents: Incident[]
  totalItems: number
  page: number
  pageSize: number
  sort: { id: string; desc: boolean } | null
  search: string
  classroomId: string
  semesterId: string
  severity: EthicsSeverity | 'ALL'
  status: IncidentStatus | 'ALL'
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:sort': [value: { id: string; desc: boolean } | null]
  'update:search': [value: string]
  'update:classroomId': [value: string]
  'update:semesterId': [value: string]
  'update:severity': [value: EthicsSeverity | 'ALL']
  'update:status': [value: IncidentStatus | 'ALL']
  rowClick: [row: Incident]
  resetFilters: []
}>()

const filterOpen = ref(false)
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
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:sort="emit('update:sort', $event)"
    @row-click="emit('rowClick', $event)"
  >
    <template #filters>
      <IncidentsFilterControls
        :kind="kind"
        :classroom-id="classroomId"
        :semester-id="semesterId"
        :severity="severity"
        :status="status"
        :classrooms="classrooms"
        :semesters="semesters"
        @update:classroom-id="emit('update:classroomId', $event)"
        @update:semester-id="emit('update:semesterId', $event)"
        @update:severity="emit('update:severity', $event)"
        @update:status="emit('update:status', $event)"
      />
    </template>

    <template #header-right>
      <SearchInput
        :model-value="search"
        placeholder="Cari santri, NIS, ringkasan..."
        class="w-48"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #mobile-filter>
      <Button
        type="button"
        variant="outline"
        class="shrink-0"
        @click="filterOpen = true"
      >
        <Filter aria-hidden="true" />
        Filter
      </Button>
    </template>

    <template #mobile-toolbar>
      <SearchInput
        :model-value="search"
        placeholder="Cari santri, NIS, ringkasan..."
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #empty>
      <DataTableEmpty
        :message="
          kind === 'TARDINESS'
            ? 'Belum ada catatan kesiangan santri.'
            : 'Belum ada catatan pelanggaran santri.'
        "
      />
    </template>
  </DataTable>

  <CounselingFilterDialog
    v-model:open="filterOpen"
    title="Filter Insiden"
    description="Saring catatan berdasarkan kelas, semester, tingkat, dan status."
    @reset="emit('resetFilters')"
  >
    <IncidentsFilterControls
      :kind="kind"
      :classroom-id="classroomId"
      :semester-id="semesterId"
      :severity="severity"
      :status="status"
      :classrooms="classrooms"
      :semesters="semesters"
      full-width
      @update:classroom-id="emit('update:classroomId', $event)"
      @update:semester-id="emit('update:semesterId', $event)"
      @update:severity="emit('update:severity', $event)"
      @update:status="emit('update:status', $event)"
    />
  </CounselingFilterDialog>
</template>
