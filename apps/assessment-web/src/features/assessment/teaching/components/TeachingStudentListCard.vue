<script setup lang="ts">
import { computed } from 'vue'
import {
  DataTable,
  DataTableEmpty,
  type DataTableColumnDef,
} from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { FinalScoreStudentDto } from '@/features/assessment/final-score'

interface TeachingStudentRow extends FinalScoreStudentDto {
  id: string
  no: number
}

const props = defineProps<{
  students: FinalScoreStudentDto[]
  loading: boolean
}>()

const rows = computed<TeachingStudentRow[]>(() =>
  props.students.map((student, index) => ({
    ...student,
    id: student.enrollmentId,
    no: index + 1,
  })),
)

function formatGender(value: string | null | undefined): string {
  if (value === 'MALE') return 'L'
  if (value === 'FEMALE') return 'P'
  return '-'
}

function formatBirthDate(value: string | null | undefined): string {
  if (!value) return ''
  const [year, month, day] = value.slice(0, 10).split('-').map(Number)
  if (!year || !month || !day) return ''
  return new Date(Date.UTC(year, month - 1, day)).toLocaleDateString('id-ID', {
    timeZone: 'UTC',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
}

function formatBirthPlaceDate(student: FinalScoreStudentDto): string {
  const place = student.studentBirthPlace?.trim() ?? ''
  const date = formatBirthDate(student.studentBirthDate)
  if (place && date) return `${place}, ${date}`
  return place || date || '-'
}

const columns: DataTableColumnDef<TeachingStudentRow>[] = [
  {
    id: 'no',
    header: 'No',
    size: 48,
    enableSorting: false,
    meta: { align: 'center', mobile: 'hide', fixed: true },
    cell: ({ row }) => String(row.original.no),
  },
  {
    id: 'studentName',
    header: 'Nama Siswa',
    meta: { align: 'left', strong: true, mobile: 'title' },
    cell: ({ row }) => row.original.studentName ?? '-',
  },
  {
    id: 'studentNis',
    header: 'NIS',
    size: 112,
    meta: { align: 'center', mobileLabel: 'NIS' },
    cell: ({ row }) => row.original.studentNis ?? '-',
  },
  {
    id: 'studentNisn',
    header: 'NISN',
    size: 128,
    meta: { align: 'center', mobileLabel: 'NISN' },
    cell: ({ row }) => row.original.studentNisn ?? '-',
  },
  {
    id: 'gender',
    header: 'L/P',
    size: 56,
    meta: { align: 'center', mobileLabel: 'L/P' },
    cell: ({ row }) => formatGender(row.original.studentGender),
  },
  {
    id: 'birthPlaceDate',
    header: 'Tempat, Tanggal Lahir',
    meta: { align: 'left', mobileLabel: 'Tempat, Tanggal Lahir' },
    cell: ({ row }) => formatBirthPlaceDate(row.original),
  },
]
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Daftar Siswa</CardTitle>
    </CardHeader>

    <CardContent variant="standard">
      <DataTable
        mobile="cards"
        :columns="columns"
        :data="rows"
        :is-loading="loading"
        item-label="siswa"
        hide-pagination
        :page-size="500"
      >
        <template #empty>
          <DataTableEmpty message="Belum ada siswa terdaftar." />
        </template>
      </DataTable>
    </CardContent>
  </Card>
</template>
