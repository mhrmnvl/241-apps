<script setup lang="ts" generic="T extends object">
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { AcademicPeriodFilter } from '@/features/lookup/semester'

defineProps<{
  columns: DataTableColumnDef<T>[]
  data: T[]
  page: number
  pageSize: number
  totalItems?: number
  pinnedColumns?: { left?: string[]; right?: string[] }
  loading: boolean
  itemLabel: string
  showSemesterFilter?: boolean
  semesterId: string
}>()

const emit = defineEmits<{
  rowClick: [row: T]
  'update:page': [page: number]
  'update:pageSize': [size: number]
  'update:semesterId': [id: string]
}>()

function changePageSize(size: number) {
  emit('update:pageSize', size)
  emit('update:page', 1)
}
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="data"
    :page="page"
    :page-size="pageSize"
    :total-items="totalItems"
    :hide-pagination="(totalItems ?? data.length) <= 50"
    :pinned-columns="pinnedColumns"
    :is-loading="loading"
    :item-label="itemLabel"
    @row-click="emit('rowClick', $event)"
    @update:page="emit('update:page', $event)"
    @update:page-size="changePageSize"
  >
    <template #filters>
      <AcademicPeriodFilter
        v-if="showSemesterFilter"
        :semester-id="semesterId"
        @update:semester-id="emit('update:semesterId', $event)"
      />
    </template>
    <template #empty>
      <DataTableEmpty
        message="Belum ada ujian yang dikerjakan siswa kelas Anda."
      />
    </template>
  </DataTable>
</template>
