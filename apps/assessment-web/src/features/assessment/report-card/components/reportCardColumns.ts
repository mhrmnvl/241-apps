import { genderInitial } from '@mts241alikhlash/web-shared/constants/labels'
import { h } from 'vue'
import { Eye, ToggleLeft, ToggleRight } from '@lucide/vue'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { ReportCardRow, ReportCardDto } from '../types'
import { publishQuestion } from './publishQuestion'

export const formatAverage = (row: ReportCardDto) => {
  const val = row.totalAverage
  return val !== null && val !== undefined ? Number(val).toFixed(2) : '-'
}

export const academicYearText = (row: ReportCardDto) =>
  row.enrollment?.semester?.academicYear?.name ?? '-'

export const semesterTermText = (row: ReportCardDto) =>
  row.enrollment?.semester?.type?.name ?? '-'

export const semesterText = (row: ReportCardDto) => {
  const parts = [semesterTermText(row), academicYearText(row)].filter(
    (v) => v !== '-',
  )
  return parts.join(' – ') || '-'
}

export const classroomText = (row: ReportCardDto) =>
  row.enrollment?.classroom?.code ?? '-'

const studentOf = (row: ReportCardDto) => row.enrollment?.student

export function buildReportCardColumns(options: {
  canPublish: boolean
  onTogglePublish: (reportCard: ReportCardDto) => void
}): DataTableColumnDef<ReportCardRow>[] {
  return [
    { id: 'no', header: 'No', cell: ({ row }) => row.original.no },
    {
      id: 'name',
      header: 'Nama Siswa',
      meta: { align: 'left', strong: true, mobile: 'title', sortable: true },
      accessorFn: (row) => studentOf(row)?.user?.profile?.name ?? '',
      cell: ({ row }) => studentOf(row.original)?.user?.profile?.name ?? '-',
    },
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => studentOf(row)?.nis ?? '',
      cell: ({ row }) => studentOf(row.original)?.nis || '-',
    },
    {
      id: 'nisn',
      header: 'NISN',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => studentOf(row)?.nisn ?? '',
      cell: ({ row }) => studentOf(row.original)?.nisn || '-',
    },
    {
      id: 'gender',
      header: 'L/P',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => studentOf(row)?.user?.profile?.gender ?? '',
      cell: ({ row }) => {
        const gender = studentOf(row.original)?.user?.profile?.gender
        return genderInitial(gender)
      },
    },
    {
      id: 'average',
      header: 'Rata-rata',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => row.totalAverage ?? -1,
      cell: ({ row }) => formatAverage(row.original),
    },
    {
      id: 'rank',
      header: 'Peringkat',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => row.rank ?? Number.MAX_SAFE_INTEGER,
      cell: ({ row }) => row.original.rank ?? '-',
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isPublished ? 'success' : 'warning' },
          () => (row.original.isPublished ? 'Diterbitkan' : 'Draf'),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const reportCard = row.original
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: options.canPublish
            ? [
                {
                  label: reportCard.isPublished
                    ? 'Batalkan Terbit'
                    : 'Terbitkan',
                  icon: reportCard.isPublished ? ToggleLeft : ToggleRight,
                  question: publishQuestion(reportCard),
                  onClick: () => options.onTogglePublish(reportCard),
                },
              ]
            : [],
        })
      },
    },
  ]
}

export function createMyReportCardColumns(
  onView: (reportCard: ReportCardDto) => void,
): DataTableColumnDef<ReportCardDto>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      id: 'academicYear',
      header: 'Tahun Ajaran',
      meta: {
        align: 'left',
        strong: true,
        mobile: 'title',
        mobileValue: academicYearText,
      },
      cell: ({ row }) => academicYearText(row.original),
    },
    {
      id: 'semester',
      header: 'Semester',
      meta: {
        align: 'center',
        mobileLabel: 'Semester',
        mobileValue: semesterTermText,
      },
      cell: ({ row }) => semesterTermText(row.original),
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ReportCardDto) =>
          gradeText(row.enrollment?.classroom?.gradeName),
      },
      cell: ({ row }) =>
        gradeText(row.original.enrollment?.classroom?.gradeName),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: classroomText,
      },
      cell: ({ row }) => classroomText(row.original),
    },
    {
      accessorKey: 'totalAverage',
      header: 'Rata-rata',
      meta: {
        align: 'center',
        mobileLabel: 'Rata-rata',
        mobileValue: formatAverage,
      },
      cell: ({ row }) => formatAverage(row.original),
    },
    {
      accessorKey: 'rank',
      header: 'Peringkat',
      meta: {
        align: 'center',
        mobileLabel: 'Peringkat',
        mobileValue: (row: ReportCardDto) => row.rank ?? '-',
      },
      cell: ({ row }) =>
        row.original.rank !== null && row.original.rank !== undefined
          ? String(row.original.rank)
          : '-',
    },
    {
      id: 'actions',
      header: 'Aksi',
      size: 72,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'icon-sm',
            'aria-label': 'Lihat Rapor',
            onClick: (event: MouseEvent) => {
              event.stopPropagation()
              onView(row.original)
            },
          },
          () => h(Eye),
        ),
    },
  ]
}
