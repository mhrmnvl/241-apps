<script setup lang="ts">
import { genderInitial } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, h } from 'vue'
import { Filter } from '@lucide/vue'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'
import {
  ActionCell,
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  ClassroomScopeFilters,
  type ScopedClassroom,
} from '@/features/lookup/classroom'
import type { Semester } from '@/features/lookup/semester'
import type { HomeroomStudentRow } from '../types'

const props = defineProps<{
  rows: HomeroomStudentRow[]
  loading: boolean
  isEvenSemester: boolean
  cocurricularActivityCount: number
  semesters: Semester[]
  gradeOptions: FilterOption[]
  classroomOptions: ScopedClassroom[]
  classroomId: string | null
}>()

const emit = defineEmits<{
  openStudent: [enrollmentId: string]
  openFilter: []
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomIdModel = defineModel<string>('classroomIdModel', {
  required: true,
})

const PERSONALITY_FIELDS = [
  'worshipConduct',
  'moralConduct',
  'diligence',
] as const

const completeness = (row: HomeroomStudentRow) => {
  const filled = [
    ...PERSONALITY_FIELDS.map(
      (field) => row[field] !== null && row[field] !== undefined,
    ),
    props.cocurricularActivityCount > 0 &&
      row.cocurriculars.length === props.cocurricularActivityCount,
    Boolean(row.homeroomNote?.trim()),
    ...(props.isEvenSemester
      ? [row.promotionStatus !== null && row.promotionStatus !== undefined]
      : []),
  ]
  return { done: filled.filter(Boolean).length, total: filled.length }
}

const textCol = (
  id: string,
  header: string,
  read: (row: HomeroomStudentRow) => string | number,
  align: 'left' | 'center' = 'center',
): DataTableColumnDef<HomeroomStudentRow> => ({
  id,
  header,
  meta: { align, mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

const columns = computed<DataTableColumnDef<HomeroomStudentRow>[]>(() => [
  {
    id: 'no',
    header: 'No',
    meta: { align: 'center', mobile: 'hide' },
    cell: ({ row }) => row.original.no,
  },
  {
    id: 'name',
    header: 'Nama',
    meta: { align: 'left', strong: true, mobile: 'title' },
    accessorFn: (row) => row.studentName ?? '',
    cell: ({ row }) => row.original.studentName ?? '-',
  },
  textCol('nis', 'NIS', (row) => row.studentNis ?? '-'),
  textCol('nisn', 'NISN', (row) => row.studentNisn ?? '-'),
  textCol('gender', 'L/P', (row) => genderInitial(row.gender)),
  textCol('completeness', 'Kelengkapan', (row) => {
    const { done, total } = completeness(row)
    return done === total ? 'Lengkap' : `${done} dari ${total} terisi`
  }),
  {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) =>
      h(ActionCell, {
        editLabel: 'Ubah',
        hideDelete: true,
        onEdit: () => emit('openStudent', row.original.enrollmentId),
      }),
  },
])

const emptyMessage = computed(() => {
  if (props.classroomOptions.length === 0) {
    return 'Tidak ada kelas yang bisa Anda lihat di semester ini.'
  }
  if (!props.classroomId) return 'Pilih tingkat dan kelas terlebih dahulu.'
  return 'Belum ada siswa di kelas ini.'
})
</script>

<template>
  <DataTable
    mobile="cards"
    :columns="columns"
    :data="rows"
    :is-loading="loading"
    item-label="siswa"
    filter-column="name"
    filter-placeholder="Cari nama siswa"
    hide-pagination
    :row-clickable="() => true"
    @row-click="
      (row: HomeroomStudentRow) => emit('openStudent', row.enrollmentId)
    "
  >
    <template #filters>
      <ClassroomScopeFilters
        v-model:semester-id="semesterId"
        v-model:grade-id="gradeId"
        v-model:classroom-id="classroomIdModel"
        :semesters="semesters"
        :grade-options="gradeOptions"
        :classrooms="classroomOptions"
        without-all
      />
    </template>
    <template #mobile-filter>
      <Button
        variant="outline"
        class="shrink-0"
        @click="emit('openFilter')"
      >
        <Filter />
        Filter
      </Button>
    </template>
    <template #empty>
      <DataTableEmpty :message="emptyMessage" />
    </template>
  </DataTable>
</template>
