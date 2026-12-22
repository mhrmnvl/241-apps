import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Copy } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { type RowDeleteContext, runRowDelete } from '@/shared/api/rowDelete'
import {
  ENTITY_SOURCE_LABELS,
  LAYOUT_TYPE_LABELS,
} from '../config/placeholders'
import type { LetterTemplate } from '../types'

export interface TemplateColumnHandlers {
  canManage: boolean
  categoryLabel: (categoryId: string) => string
  onEdit: (template: LetterTemplate) => void
  onDuplicate: (template: LetterTemplate) => void
  onDelete: (template: LetterTemplate) => Promise<void>
}

export function createTemplateColumns(
  handlers: TemplateColumnHandlers,
): TableColumn<LetterTemplate>[] {
  const columns: TableColumn<LetterTemplate>[] = [
    {
      accessorKey: 'name',
      header: 'Nama Template',
      meta: {
        strong: true,
        mobile: 'title',
      },
    },
    {
      accessorFn: (row) => handlers.categoryLabel(row.categoryId),
      id: 'category',
      header: 'Kategori',
      meta: {
        mobileLabel: 'Kategori',
        mobileValue: (row) => handlers.categoryLabel(row.categoryId),
      },
    },
    {
      accessorKey: 'layoutType',
      header: 'Tata Letak',
      meta: {
        align: 'center',
        mobileLabel: 'Tata Letak',
        mobileValue: (row) => LAYOUT_TYPE_LABELS[row.layoutType],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.layoutType === 'DECREE' ? 'info' : 'outline',
          },
          () => LAYOUT_TYPE_LABELS[row.original.layoutType],
        ),
    },
    {
      accessorKey: 'entitySource',
      header: 'Sumber Entitas',
      meta: {
        mobileLabel: 'Sumber Entitas',
        mobileValue: (row) => ENTITY_SOURCE_LABELS[row.entitySource],
      },
      cell: ({ row }) => ENTITY_SOURCE_LABELS[row.original.entitySource],
    },
    {
      accessorKey: 'hasAppendix',
      header: 'Lampiran',
      meta: {
        align: 'center',
        mobileLabel: 'Lampiran',
        mobileValue: (row) => (row.hasAppendix ? 'Ya' : 'Tidak'),
      },
      cell: ({ row }) => (row.original.hasAppendix ? 'Ya' : 'Tidak'),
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
          'data-testid': 'template-actions-cell',
          'data-template-id': row.original.id,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Template ${row.original.name}?`,
          deleteDescription:
            'Template yang dihapus tidak akan tampil di pilihan penyusunan surat baru.',
          items: [
            {
              label: 'Duplikat',
              icon: Copy,
              onClick: () => handlers.onDuplicate(row.original),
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
