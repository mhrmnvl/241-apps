import { h } from 'vue'
import { ToggleLeft, ToggleRight } from '@lucide/vue'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { RaporRow, ReportCardDto } from '../types'

export const formatAverage = (row: ReportCardDto) => {
  const val = row.totalAverage
  return val !== null && val !== undefined ? Number(val).toFixed(2) : '-'
}

export const semesterText = (row: ReportCardDto) => {
  const semester = row.enrollment?.semester
  const year = semester?.academicYear?.name
  const term =
    semester?.type?.name === 'ODD'
      ? 'Ganjil'
      : semester?.type?.name === 'EVEN'
        ? 'Genap'
        : (semester?.type?.name ?? null)
  return [term, year].filter(Boolean).join(' – ') || '-'
}

export const classroomText = (row: ReportCardDto) =>
  row.enrollment?.classroom?.code ?? '-'

const studentOf = (row: ReportCardDto) => row.enrollment?.student

export function buildRaporColumns(options: {
  canPublish: boolean
  onTogglePublish: (rapor: ReportCardDto) => void
}): DataTableColumnDef<RaporRow>[] {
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
        return gender === 'MALE' ? 'L' : gender === 'FEMALE' ? 'P' : '-'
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
        const rapor = row.original
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: options.canPublish
            ? [
                {
                  label: rapor.isPublished ? 'Batalkan Terbit' : 'Terbitkan',
                  icon: rapor.isPublished ? ToggleLeft : ToggleRight,
                  onClick: () => options.onTogglePublish(rapor),
                },
              ]
            : [],
        })
      },
    },
  ]
}

export function createMyRaporColumns(
  onView: (rapor: ReportCardDto) => void,
): DataTableColumnDef<ReportCardDto>[] {
  return [
    {
      id: 'semester',
      header: 'Semester',
      meta: { align: 'left', strong: true, mobileLabel: 'Semester' },
      cell: ({ row }) => semesterText(row.original),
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
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: () => 'Terbit',
      },
      cell: () => h(Badge, { variant: 'success' }, () => 'Terbit'),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Lihat Rapor',
          hideEdit: true,
          hideDelete: true,
          onView: () => onView(row.original),
        }),
    },
  ]
}
