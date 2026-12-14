import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import { ASSESSMENT_TYPE_LABELS } from '../constants/category'
import type { AssessmentItem, AssessmentItemColumnActions } from '../types'

function formatItemDate(value?: string | null): string {
  if (!value) return '-'
  const [year, month, day] = value.split('-').map(Number)
  return new Date(Date.UTC(year, month - 1, day)).toLocaleDateString('id-ID', {
    timeZone: 'UTC',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
}

function filledText(item: AssessmentItem): string {
  if (item.studentCount === undefined || item.studentCount === null) return '-'
  if (item.studentCount === 0) return '0/0'
  return `${item.gradedCount ?? 0}/${item.studentCount}`
}

export function gradingStatus(item: AssessmentItem): {
  label: string
  variant: BadgeVariants['variant']
} {
  if (item.studentCount === undefined || item.studentCount === null) {
    return { label: '-', variant: 'outline' }
  }
  if (item.studentCount === 0) {
    return { label: 'Belum Ada Siswa', variant: 'outline' }
  }
  const graded = item.gradedCount ?? 0
  if (graded >= item.studentCount) {
    return { label: 'Selesai', variant: 'success' }
  }
  if (graded > 0) {
    return { label: 'Belum Selesai', variant: 'warning' }
  }
  return { label: 'Belum Dinilai', variant: 'destructive' }
}

export function createAssessmentItemColumns(
  actions: AssessmentItemColumnActions,
): DataTableColumnDef<AssessmentItem>[] {
  const nameLabel = actions.nameLabel ?? 'Nama Tugas'
  const typeColumns: DataTableColumnDef<AssessmentItem>[] = actions.hideType
    ? []
    : [
        {
          id: 'type',
          header: 'Tipe',
          meta: {
            align: 'center',
            mobileLabel: 'Tipe',
            mobileValue: (row: AssessmentItem) =>
              ASSESSMENT_TYPE_LABELS[row.type],
          },
          cell: ({ row }) => ASSESSMENT_TYPE_LABELS[row.original.type],
        },
      ]

  const nameColumn: DataTableColumnDef<AssessmentItem> = {
    id: 'name',
    header: nameLabel,
    meta: { align: 'left', strong: true, mobileLabel: nameLabel },
    cell: ({ row }) => row.original.name,
  }

  const dateColumns: DataTableColumnDef<AssessmentItem>[] = actions.showDate
    ? [
        {
          id: 'assessmentDate',
          header: 'Tanggal',
          accessorFn: (row) => row.assessmentDate ?? '',
          meta: {
            align: 'center',
            mobileLabel: 'Tanggal',
            mobileValue: (row: AssessmentItem) =>
              formatItemDate(row.assessmentDate),
          },
          cell: ({ row }) => formatItemDate(row.original.assessmentDate),
        },
      ]
    : []

  const detailColumns: DataTableColumnDef<AssessmentItem>[] = [
    {
      id: 'maxScore',
      header: 'Skor Maks',
      meta: {
        align: 'center',
        mobileLabel: 'Skor Maks',
        mobileValue: (row: AssessmentItem) => row.maxScore,
      },
      cell: ({ row }) => row.original.maxScore,
    },
  ]

  const statusColumns: DataTableColumnDef<AssessmentItem>[] = actions.showStatus
    ? [
        {
          id: 'filled',
          header: 'Terisi',
          meta: {
            align: 'center',
            mobileLabel: 'Terisi',
            mobileValue: filledText,
          },
          cell: ({ row }) => h('span', {}, filledText(row.original)),
        },
        {
          id: 'status',
          header: 'Status',
          meta: {
            align: 'center',
            mobileLabel: 'Status',
            mobileValue: (row: AssessmentItem) => gradingStatus(row).label,
          },
          cell: ({ row }) => {
            const { label, variant } = gradingStatus(row.original)
            return h(Badge, { variant }, () => label)
          },
        },
      ]
    : []

  const actionColumn: DataTableColumnDef<AssessmentItem> = {
    id: 'actions',
    header: 'Aksi',
    enableSorting: false,
    meta: { align: 'center' },
    cell: ({ row }) => {
      const item = row.original
      return h(ActionCell, {
        editLabel: 'Ubah',
        manageLabel: actions.onGrade ? 'Nilai' : undefined,
        hideEdit: actions.canUpdate === false,
        hideDelete: actions.canDelete === false,
        deleteTitle: 'Hapus Tugas?',
        deleteDescription:
          'Tugas ini beserta nilai siswa yang terkait akan dihapus secara permanen.',
        onEdit: () => actions.onEdit?.(item),
        onManage: () => actions.onGrade?.(item),
        onDelete: (callbacks: {
          closeAlert: () => void
          setLoading: (v: boolean) => void
        }) => actions.onDelete?.(item, callbacks),
      })
    },
  }

  return actions.typeFirst
    ? [
        ...typeColumns,
        nameColumn,
        ...dateColumns,
        ...detailColumns,
        ...statusColumns,
        actionColumn,
      ]
    : [
        nameColumn,
        ...dateColumns,
        ...typeColumns,
        ...detailColumns,
        ...statusColumns,
        actionColumn,
      ]
}
