import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  ETHICS_SEVERITY_LABELS,
  ETHICS_SEVERITY_VARIANTS,
} from '@/shared/labels'
import type { EthicsRule } from '../types'

export interface EthicsColumnHandlers {
  canManage: boolean
  onEdit: (rule: EthicsRule) => void
  onDelete: (rule: EthicsRule) => Promise<boolean>
}

export function createEthicsColumns(
  handlers: EthicsColumnHandlers,
): TableColumn<EthicsRule>[] {
  const columns: TableColumn<EthicsRule>[] = [
    {
      accessorKey: 'sortOrder',
      header: 'Urutan',
      meta: { align: 'center', sortable: true, mobileLabel: 'Urutan' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, String(row.original.sortOrder)),
    },
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: { sortable: true, mobileLabel: 'Kode' },
      cell: ({ row }) =>
        h('span', { class: 'font-medium tabular-nums' }, row.original.code),
    },
    {
      accessorKey: 'article',
      header: 'Pasal',
      enableSorting: false,
      meta: { mobileLabel: 'Pasal' },
    },
    {
      accessorKey: 'title',
      header: 'Aturan',
      enableSorting: false,
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'font-medium' }, row.original.title),
          h(
            'span',
            { class: 'line-clamp-2 text-xs text-muted-foreground' },
            row.original.description,
          ),
          row.original.defaultSanction
            ? h(
                'span',
                { class: 'text-xs text-muted-foreground' },
                `Sanksi: ${row.original.defaultSanction}`,
              )
            : null,
        ]),
    },
    {
      accessorKey: 'severity',
      header: 'Tingkat',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Tingkat',
        mobileValue: (row) => ETHICS_SEVERITY_LABELS[row.severity],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: ETHICS_SEVERITY_VARIANTS[row.original.severity] },
          () => ETHICS_SEVERITY_LABELS[row.original.severity],
        ),
    },
    {
      accessorKey: 'points',
      header: 'Poin',
      meta: { align: 'right', sortable: true, mobileLabel: 'Poin' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, String(row.original.points)),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row) => (row.isActive ? 'Aktif' : 'Nonaktif'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'success' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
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
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus aturan "${row.original.code}"?`,
          deleteDescription:
            'Aturan kode etik yang dihapus tidak lagi tersedia untuk pencatatan pelanggaran baru.',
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
