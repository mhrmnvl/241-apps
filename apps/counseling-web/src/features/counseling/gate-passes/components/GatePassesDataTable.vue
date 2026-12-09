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
import type { GatePass, GatePassDirection, GatePassStatus } from '../types'
import GatePassesFilterControls from './GatePassesFilterControls.vue'

defineProps<{
  columns: TableColumn<GatePass>[]
  gatePasses: GatePass[]
  totalItems: number
  page: number
  pageSize: number
  sort: { id: string; desc: boolean } | null
  search: string
  direction: GatePassDirection | 'ALL'
  status: GatePassStatus | 'ALL'
  classroomId: string
  semesterId: string
  passDate: string
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  isLoading: boolean
}>()

const emit = defineEmits<{
  'update:page': [value: number]
  'update:pageSize': [value: number]
  'update:sort': [value: { id: string; desc: boolean } | null]
  'update:search': [value: string]
  'update:direction': [value: GatePassDirection | 'ALL']
  'update:status': [value: GatePassStatus | 'ALL']
  'update:classroomId': [value: string]
  'update:semesterId': [value: string]
  'update:passDate': [value: string]
  resetFilters: []
}>()

const filterOpen = ref(false)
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
    @update:page="emit('update:page', $event)"
    @update:page-size="emit('update:pageSize', $event)"
    @update:sort="emit('update:sort', $event)"
  >
    <template #filters>
      <GatePassesFilterControls
        :direction="direction"
        :status="status"
        :classroom-id="classroomId"
        :semester-id="semesterId"
        :pass-date="passDate"
        :classrooms="classrooms"
        :semesters="semesters"
        @update:direction="emit('update:direction', $event)"
        @update:status="emit('update:status', $event)"
        @update:classroom-id="emit('update:classroomId', $event)"
        @update:semester-id="emit('update:semesterId', $event)"
        @update:pass-date="emit('update:passDate', $event)"
      />
    </template>

    <template #header-right>
      <SearchInput
        :model-value="search"
        placeholder="Cari no. izin, santri, alasan..."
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
        placeholder="Cari no. izin, santri, alasan..."
        class="w-full"
        @update:model-value="emit('update:search', $event ?? '')"
      />
    </template>

    <template #empty>
      <DataTableEmpty message="Belum ada catatan izin keluar-masuk santri." />
    </template>
  </DataTable>

  <CounselingFilterDialog
    v-model:open="filterOpen"
    title="Filter Izin Keluar-Masuk"
    description="Saring catatan izin berdasarkan jenis, status, kelas, semester, dan tanggal."
    @reset="emit('resetFilters')"
  >
    <GatePassesFilterControls
      :direction="direction"
      :status="status"
      :classroom-id="classroomId"
      :semester-id="semesterId"
      :pass-date="passDate"
      :classrooms="classrooms"
      :semesters="semesters"
      full-width
      @update:direction="emit('update:direction', $event)"
      @update:status="emit('update:status', $event)"
      @update:classroom-id="emit('update:classroomId', $event)"
      @update:semester-id="emit('update:semesterId', $event)"
      @update:pass-date="emit('update:passDate', $event)"
    />
  </CounselingFilterDialog>
</template>
