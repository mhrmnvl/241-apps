import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { RouterLink } from 'vue-router'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CASE_CATEGORY_LABELS,
  CASE_STATUS_LABELS,
  CASE_STATUS_VARIANTS,
} from '@/shared/labels'
import type { CaseItem } from '../types'

export interface CaseColumnHandlers {
  canUpdate: boolean
  canDelete: boolean
  onView: (item: CaseItem) => void
  onEdit: (item: CaseItem) => void
  onDelete: (item: CaseItem) => Promise<boolean>
}

export function createCasesColumns(
  handlers: CaseColumnHandlers,
): TableColumn<CaseItem>[] {
  const columns: TableColumn<CaseItem>[] = [
    {
      accessorKey: 'caseNumber',
      header: 'No. Kasus',
      meta: { sortable: true, mobileLabel: 'No. Kasus' },
      cell: ({ row }) =>
        h(
          RouterLink,
          {
            to: `/cases/${row.original.id}`,
            class: 'font-medium text-primary tabular-nums hover:underline',
          },
          () => row.original.caseNumber,
        ),
    },
    {
      accessorKey: 'studentName',
      header: 'Santri',
      enableSorting: false,
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h(
            RouterLink,
            {
              to: `/students/${row.original.studentId}`,
              class: 'font-medium hover:underline',
            },
            () => row.original.studentName,
          ),
          h(
            'span',
            { class: 'text-xs text-muted-foreground tabular-nums' },
            [
              row.original.studentNis ? `NIS ${row.original.studentNis}` : null,
              row.original.classroomName,
            ]
              .filter(Boolean)
              .join(' · ') || '-',
          ),
        ]),
    },
    {
      accessorKey: 'title',
      header: 'Judul Kasus',
      enableSorting: false,
      meta: { mobileLabel: 'Judul Kasus' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'line-clamp-2 font-medium' }, row.original.title),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            CASE_CATEGORY_LABELS[row.original.category],
          ),
        ]),
    },
    {
      accessorKey: 'assignedCounselorName',
      header: 'Konselor',
      enableSorting: false,
      meta: {
        mobileLabel: 'Konselor',
        mobileValue: (row) => row.assignedCounselorName ?? '-',
      },
      cell: ({ row }) => row.original.assignedCounselorName ?? '-',
    },
    {
      accessorKey: 'openedOn',
      header: 'Tanggal Buka',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal Buka',
        mobileValue: (row) => formatDate(row.openedOn),
      },
      cell: ({ row }) => formatDate(row.original.openedOn),
    },
    {
      accessorKey: 'sessionCount',
      header: 'Sesi',
      enableSorting: false,
      meta: { align: 'right', mobileLabel: 'Sesi' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums' },
          `${row.original.sessionCount} sesi`,
        ),
    },
    {
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Status',
        mobileValue: (row) => CASE_STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: CASE_STATUS_VARIANTS[row.original.status] },
          () => CASE_STATUS_LABELS[row.original.status],
        ),
    },
  ]

  if (handlers.canUpdate || handlers.canDelete) {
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
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus kasus "${row.original.caseNumber}"?`,
          deleteDescription:
            'Kasus konseling beserta sesi terkait tidak lagi tampil di daftar aktif.',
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
