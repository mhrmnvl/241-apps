import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { ReferenceRecord } from '../types'

export interface ReferenceColumnOptions {
  showCode: boolean
  codeLabel: string
  nameLabel: string
  singularLabel: string
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: ReferenceRecord) => void
  onDelete: (item: ReferenceRecord) => Promise<void>
}

export function createReferenceColumns(
  options: ReferenceColumnOptions,
): TableColumn<ReferenceRecord>[] {
  const columns: TableColumn<ReferenceRecord>[] = []

  if (options.showCode) {
    columns.push({
      accessorKey: 'code',
      header: options.codeLabel,
      meta: { mobileLabel: options.codeLabel },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () => row.original.code ?? '-'),
    })
  }

  columns.push(
    {
      accessorKey: 'name',
      header: options.nameLabel,
      meta: { strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: { align: 'center', mobileLabel: 'Status' },
      cell: ({ row }) =>
        h(
          'div',
          { class: 'flex justify-center' },
          h(
            Badge,
            { variant: row.original.isActive ? 'outline' : 'secondary' },
            () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
          ),
        ),
    },
  )

  if (options.canUpdate || options.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: !options.canUpdate,
          hideDelete: !options.canDelete,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus ${options.singularLabel}?`,
          deleteDescription: `Apakah Anda yakin ingin menghapus ${row.original.name}? Tindakan ini tidak dapat dibatalkan.`,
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
