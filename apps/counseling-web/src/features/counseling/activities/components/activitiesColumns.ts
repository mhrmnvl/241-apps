import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { formatCounselingDate } from '@/shared/format'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
  ACTIVITY_STATUS_VARIANTS,
} from '@/shared/labels'
import type { TableColumn } from '@/shared/table'
import type { Activity } from '../types'

export interface ActivityColumnHandlers {
  canManage: boolean
  onView: (row: Activity) => void
  onEdit: (row: Activity) => void
  onDelete: (row: Activity) => Promise<boolean>
}

function formatDateRange(start: string, end: string): string {
  const startText = formatCounselingDate(start)
  const endText = formatCounselingDate(end)
  return start === end ? startText : `${startText} – ${endText}`
}

export function createActivitiesColumns(
  handlers: ActivityColumnHandlers,
): TableColumn<Activity>[] {
  const columns: TableColumn<Activity>[] = [
    {
      accessorKey: 'startDate',
      header: 'Tanggal Pelaksanaan',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row) => formatDateRange(row.startDate, row.endDate),
      },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5 tabular-nums' }, [
          h(
            'span',
            formatDateRange(row.original.startDate, row.original.endDate),
          ),
          row.original.academicYearLabel
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                `TA ${row.original.academicYearLabel}`,
              )
            : null,
        ]),
    },
    {
      accessorKey: 'title',
      header: 'Nama Kegiatan',
      meta: {
        sortable: true,
        strong: true,
        mobile: 'title',
      },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            RouterLink,
            {
              to: `/activities/${row.original.id}`,
              class: 'font-medium text-primary hover:underline',
            },
            () => row.original.title,
          ),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            [
              ACTIVITY_CATEGORY_LABELS[row.original.category],
              row.original.location,
            ]
              .filter(Boolean)
              .join(' · '),
          ),
        ]),
    },
    {
      accessorKey: 'picNameSnapshot',
      header: 'Penanggung Jawab',
      enableSorting: false,
      meta: {
        mobileLabel: 'Penanggung Jawab',
        mobileValue: (row) => row.picNameSnapshot ?? '-',
      },
      cell: ({ row }) => row.original.picNameSnapshot ?? '-',
    },
    {
      accessorKey: 'documentCount',
      header: 'Arsip & Surat',
      enableSorting: false,
      meta: { align: 'right', mobileLabel: 'Arsip & Surat' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-xs text-muted-foreground tabular-nums' },
          `${row.original.documentCount} dok · ${row.original.linkedLetterCount} surat`,
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Status',
        mobileValue: (row) => ACTIVITY_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: ACTIVITY_STATUS_VARIANTS[row.original.status] },
          () => ACTIVITY_STATUS_LABELS[row.original.status],
        ),
    },
  ]

  if (handlers.canManage) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Detail',
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: false,
          hideDelete: false,
          deleteTitle: `Hapus kegiatan "${row.original.title}"?`,
          deleteDescription:
            'Arsip kegiatan beserta daftar dokumennya tidak lagi tampil di daftar aktif.',
          onView: () => handlers.onView(row.original),
          onEdit: () => handlers.onEdit(row.original),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(row.original)
              setLoading(false)
              closeAlert()
            } catch {
              setLoading(false)
            }
          },
        }),
    })
  }

  return columns
}
