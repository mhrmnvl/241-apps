<script setup lang="ts">
import { computed, h } from 'vue'
import { Filter } from '@lucide/vue'
import {
  ActionCell,
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'
import type { ClassroomDrillRow, GradeDrillRow } from '../types'

const props = defineProps<{
  level: 'grade' | 'classroom'
  gradeRows: GradeDrillRow[]
  classroomRows: ClassroomDrillRow[]
  studentCounts: Map<string, number>
  semesters: Semester[]
  loading: boolean
  emptyMessage: string
}>()

const emit = defineEmits<{
  openGrade: [id: string]
  openClassroom: [id: string]
  openFilter: []
}>()

const semesterId = defineModel<string>('semesterId', { required: true })

const gradeColumns = computed<DataTableColumnDef<GradeDrillRow>[]>(() => [
  {
    accessorKey: 'name',
    header: 'Tingkat',
    meta: { sortKind: 'grade', align: 'left', strong: true },
    cell: ({ row }) => row.original.name,
  },
  {
    accessorKey: 'classroomCount',
    header: 'Jumlah Kelas',
    meta: {
      align: 'center',
      mobileLabel: 'Jumlah Kelas',
      mobileValue: (row: GradeDrillRow) => `${row.classroomCount} kelas`,
    },
    cell: ({ row }) => `${row.original.classroomCount} kelas`,
  },
  {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        viewLabel: 'Buka',
        hideEdit: true,
        hideDelete: true,
        onView: () => emit('openGrade', row.original.id),
      }),
  },
])

const classroomColumns = computed<DataTableColumnDef<ClassroomDrillRow>[]>(
  () => [
    {
      accessorKey: 'name',
      header: 'Kelas',
      meta: { sortKind: 'grade', align: 'left', strong: true },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'studentCount',
      header: 'Jumlah Siswa',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Siswa',
        mobileValue: (row: ClassroomDrillRow) =>
          props.studentCounts.has(row.id)
            ? `${props.studentCounts.get(row.id)} siswa`
            : '-',
      },
      cell: ({ row }) =>
        props.studentCounts.has(row.original.id)
          ? `${props.studentCounts.get(row.original.id)} siswa`
          : '-',
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onView: () => emit('openClassroom', row.original.id),
        }),
    },
  ],
)
</script>

<template>
  <DataTable
    v-if="level === 'grade'"
    mobile="cards"
    :columns="gradeColumns"
    :data="gradeRows"
    :total-items="gradeRows.length"
    :is-loading="loading"
    item-label="tingkat"
    :row-clickable="() => true"
    hide-per-page
    hide-pagination
    @row-click="(row: GradeDrillRow) => emit('openGrade', row.id)"
  >
    <template #filters>
      <AcademicPeriodFilter
        v-model:semester-id="semesterId"
        :semesters="semesters"
      />
    </template>
    <template #mobile-filter>
      <Button
        variant="outline"
        class="shrink-0"
        @click="emit('openFilter')"
      >
        <Filter class="size-4" />
        Filter
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>

  <DataTable
    v-else
    mobile="cards"
    :columns="classroomColumns"
    :data="classroomRows"
    :total-items="classroomRows.length"
    :is-loading="loading"
    item-label="kelas"
    :row-clickable="() => true"
    hide-per-page
    hide-pagination
    @row-click="(row: ClassroomDrillRow) => emit('openClassroom', row.id)"
  >
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>
</template>
