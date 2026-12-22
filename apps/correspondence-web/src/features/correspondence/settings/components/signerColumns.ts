import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Power, Star } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { type RowDeleteContext, runRowDelete } from '@/shared/api/rowDelete'
import type { CorrespondenceSigner } from '../types'

export interface SignerColumnHandlers {
  canManage: boolean
  onEdit: (signer: CorrespondenceSigner) => void
  onSetDefault: (signer: CorrespondenceSigner) => void
  onToggleActive: (signer: CorrespondenceSigner) => void
  onDelete: (signer: CorrespondenceSigner) => Promise<void>
}

export function createSignerColumns(
  handlers: SignerColumnHandlers,
): TableColumn<CorrespondenceSigner>[] {
  const columns: TableColumn<CorrespondenceSigner>[] = [
    {
      accessorKey: 'name',
      header: 'Nama Penandatangan',
      meta: {
        strong: true,
        mobile: 'title',
      },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-wrap items-center gap-2' }, [
          h('span', row.original.name),
          row.original.isDefault
            ? h(Badge, { variant: 'info' }, () => 'Default')
            : null,
        ]),
    },
    {
      accessorKey: 'title',
      header: 'Jabatan Tampil',
      meta: {
        mobileLabel: 'Jabatan',
      },
    },
    {
      accessorKey: 'nip',
      header: 'NIP',
      meta: {
        mobileLabel: 'NIP',
        mobileValue: (row) => row.nip || '-',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.nip || '-'),
    },
    {
      accessorFn: (row) => (row.signatureStorageKey ? 1 : 0),
      id: 'signature',
      header: 'Gambar TTD',
      meta: {
        align: 'center',
        mobileLabel: 'Gambar TTD',
        mobileValue: (row) =>
          row.signatureStorageKey ? 'Tersedia' : 'Belum Ada',
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: row.original.signatureStorageKey ? 'success' : 'secondary',
          },
          () => (row.original.signatureStorageKey ? 'Tersedia' : 'Belum Ada'),
        ),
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
      cell: ({ row }) => {
        const items: {
          label: string
          icon: typeof Star
          onClick: () => void
        }[] = []
        if (!row.original.isDefault && row.original.isActive) {
          items.push({
            label: 'Jadikan Default',
            icon: Star,
            onClick: () => handlers.onSetDefault(row.original),
          })
        }
        items.push({
          label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
          icon: Power,
          onClick: () => handlers.onToggleActive(row.original),
        })

        return h(ActionCell, {
          'data-testid': 'signer-actions-cell',
          'data-signer-id': row.original.id,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Penandatangan ${row.original.name}?`,
          deleteDescription:
            'Penandatangan yang dihapus tidak akan muncul untuk surat baru, tetapi arsip surat lama tetap utuh.',
          items,
          onEdit: () => handlers.onEdit(row.original),
          onDelete: (ctx: RowDeleteContext) =>
            runRowDelete(() => handlers.onDelete(row.original), ctx),
        })
      },
    })
  }

  return columns
}
