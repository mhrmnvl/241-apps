import { h } from 'vue'
import { ListChecks, Send } from '@lucide/vue'
import {
  ActionCell,
  type DataTableColumnDef,
  confirmedDelete,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { SUBMISSION_STATUS_BADGES } from '@/shared/submissionStatus'
import type { CocurricularActivity } from '../types'

export { createCocurricularStudentColumns } from './cocurricularStudentColumns'

export function createCocurricularActivityColumns(options: {
  canManage: () => boolean
  totalStudents: () => number
  scoredCount: (activity: CocurricularActivity) => number
  onSend?: (activity: CocurricularActivity) => void
  onOpenScoring: (activity: CocurricularActivity) => void
  onEdit: (activity: CocurricularActivity) => void
  onDelete: (activity: CocurricularActivity) => Promise<void>
}): DataTableColumnDef<CocurricularActivity>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 56,
      meta: { align: 'center' },
      cell: ({ row }) => row.index + 1,
    },
    {
      id: 'dimension',
      accessorFn: (row) => row.dimension,
      header: 'DPL/Panca Cinta',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.dimension,
    },
    {
      id: 'description',
      accessorFn: (row) => row.description,
      header: 'Deskripsi',
      meta: {
        align: 'left',
        mobileLabel: 'Deskripsi',
        mobileValue: (row: CocurricularActivity) => row.description,
      },
      cell: ({ row }) => {
        const text = row.original.description?.trim()
        return h(
          'span',
          {
            class: text
              ? 'block min-w-56 whitespace-normal break-words normal-nums'
              : 'text-muted-foreground',
          },
          text || '-',
        )
      },
    },
    {
      id: 'status',
      header: 'Status',
      size: 148,
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: CocurricularActivity) =>
          SUBMISSION_STATUS_BADGES[row.submissionStatus].label,
      },
      cell: ({ row }) => {
        const badge = SUBMISSION_STATUS_BADGES[row.original.submissionStatus]
        return h(Badge, { variant: badge.variant }, () => badge.label)
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !row.original.canEdit || !options.canManage(),
          hideDelete: !row.original.canEdit || !options.canManage(),
          deleteTitle: `Hapus ${row.original.dimension}?`,
          deleteDescription:
            'Kegiatan dan nilai semua siswanya akan dihapus dari rapor.',
          items: [
            {
              label: options.canManage() ? 'Penilaian' : 'Lihat Nilai',
              icon: ListChecks,
              onClick: () => options.onOpenScoring(row.original),
            },
            ...(options.canManage() && options.onSend
              ? [
                  {
                    label: row.original.submittedAt ? 'Kirim Ulang' : 'Kirim',
                    icon: Send,
                    onClick: () => options.onSend?.(row.original),
                  },
                ]
              : []),
          ],
          onEdit: () => options.onEdit(row.original),
          onDelete: confirmedDelete(() => options.onDelete(row.original)),
        }),
    },
  ]
}
