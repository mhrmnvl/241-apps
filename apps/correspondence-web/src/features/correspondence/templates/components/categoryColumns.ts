import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Hash } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { type RowDeleteContext, runRowDelete } from '@/shared/api/rowDelete'
import { LAYOUT_TYPE_LABELS } from '../config/placeholders'
import type { LetterCategoryWithSequence } from '../types'

export interface CategoryColumnHandlers {
  selectedYear: number
  canManage: boolean
  onEdit: (category: LetterCategoryWithSequence) => void
  onSequence: (category: LetterCategoryWithSequence) => void
  onDelete: (category: LetterCategoryWithSequence) => Promise<void>
}

function formatSequence(category: LetterCategoryWithSequence): string {
  return String(category.lastNumber).padStart(category.sequencePadding, '0')
}

export function createCategoryColumns(
  handlers: CategoryColumnHandlers,
): TableColumn<LetterCategoryWithSequence>[] {
  const columns: TableColumn<LetterCategoryWithSequence>[] = [
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: {
        mobileLabel: 'Kode',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums font-medium' }, row.original.code),
    },
    {
      accessorKey: 'name',
      header: 'Nama Kategori',
      meta: {
        strong: true,
        mobile: 'title',
      },
    },
    {
      accessorKey: 'defaultLayout',
      header: 'Tata Letak Default',
      meta: {
        mobileLabel: 'Tata Letak',
        mobileValue: (row) => LAYOUT_TYPE_LABELS[row.defaultLayout],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant:
              row.original.defaultLayout === 'DECREE' ? 'info' : 'outline',
          },
          () => LAYOUT_TYPE_LABELS[row.original.defaultLayout],
        ),
    },
    {
      accessorKey: 'numberPattern',
      header: 'Pola Nomor',
      meta: {
        mobileLabel: 'Pola Nomor',
        mobileValue: (row) => row.numberPattern || 'Default pengaturan',
      },
      cell: ({ row }) =>
        row.original.numberPattern
          ? h('span', { class: 'tabular-nums' }, row.original.numberPattern)
          : h('span', { class: 'text-muted-foreground' }, 'Default pengaturan'),
    },
    {
      accessorKey: 'lastNumber',
      header: `Urutan (${handlers.selectedYear})`,
      meta: {
        align: 'center',
        mobileLabel: `Urutan (${handlers.selectedYear})`,
        mobileValue: (row) => formatSequence(row),
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, formatSequence(row.original)),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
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
          'data-testid': 'category-actions-cell',
          'data-category-code': row.original.code,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Kategori ${row.original.name}?`,
          deleteDescription:
            'Kategori yang masih digunakan pada template atau surat tidak disarankan untuk dihapus.',
          items: [
            {
              label: 'Atur Nomor Urut',
              icon: Hash,
              onClick: () => handlers.onSequence(row.original),
            },
          ],
          onEdit: () => handlers.onEdit(row.original),
          onDelete: (ctx: RowDeleteContext) =>
            runRowDelete(() => handlers.onDelete(row.original), ctx),
        }),
    })
  }

  return columns
}
