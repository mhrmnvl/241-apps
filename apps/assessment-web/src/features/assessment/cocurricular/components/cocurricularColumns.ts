import { h } from 'vue'
import { ListChecks, Send } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import type { CocurricularActivity } from '../types'

export { createCocurricularStudentColumns } from './cocurricularStudentColumns'

function activityStatus(activity: CocurricularActivity): {
  label: string
  variant: BadgeVariants['variant']
} {
  if (activity.hasUnsentChanges) {
    return { label: 'Perlu Kirim Ulang', variant: 'warning' }
  }
  if (activity.submittedAt) {
    return { label: 'Terkirim', variant: 'success' }
  }
  return { label: 'Belum Terkirim', variant: 'destructive' }
}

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
        mobileValue: (row: CocurricularActivity) => activityStatus(row).label,
      },
      cell: ({ row }) => {
        const badge = activityStatus(row.original)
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
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await options.onDelete(row.original)
              closeAlert()
            } finally {
              setLoading(false)
            }
          },
        }),
    },
  ]
}
