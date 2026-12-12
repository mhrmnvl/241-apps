import { h } from 'vue'
import { ChevronDown, ChevronUp, Plus, Power } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { FUND_KIND_LABELS, RESTRICTION_LABELS } from '../../shared/config'
import type { FundItem, TableColumn } from '../../shared/types'

export interface FundColumnHandlers {
  isExpanded: (fund: FundItem) => boolean
  onToggleExpand: (fund: FundItem) => void
  onAddCategory: (fund: FundItem) => void
  onEdit: (fund: FundItem) => void
  onToggleStatus: (fund: FundItem) => void
  onDelete: (fund: FundItem) => Promise<void>
}

export function createFundColumns(
  handlers: FundColumnHandlers,
): TableColumn<FundItem>[] {
  return [
    {
      id: 'expand',
      header: '',
      size: 40,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => {
        const expanded = handlers.isExpanded(row.original)
        return h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'icon-xs',
            class: '-mx-2',
            'data-testid': `expand-fund-${row.original.code}`,
            'aria-label': expanded
              ? `Tutup kategori ${row.original.name}`
              : `Buka kategori ${row.original.name}`,
            'aria-expanded': expanded,
            onClick: (event: Event) => {
              event.stopPropagation()
              handlers.onToggleExpand(row.original)
            },
          },
          () => h(expanded ? ChevronUp : ChevronDown),
        )
      },
    },
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: {
        align: 'left',
        mobileLabel: 'Kode',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.code),
    },
    {
      accessorKey: 'name',
      header: 'Nama Pos',
      meta: {
        strong: true,
        mobile: 'title',
      },
      cell: ({ row }) =>
        h('div', { class: 'flex items-center gap-1.5' }, [
          h(
            'span',
            handlers.isExpanded(row.original)
              ? { class: 'text-primary' }
              : undefined,
            row.original.name,
          ),
          row.original.isSystem
            ? h(Badge, { variant: 'outline' }, () => 'Sistem')
            : null,
        ]),
    },
    {
      accessorKey: 'restriction',
      header: 'Pembatasan',
      meta: {
        align: 'center',
        mobileLabel: 'Pembatasan',
        mobileValue: (row: FundItem) => RESTRICTION_LABELS[row.restriction],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant:
              row.original.restriction === 'RESTRICTED' ? 'warning' : 'info',
          },
          () => RESTRICTION_LABELS[row.original.restriction],
        ),
    },
    {
      accessorKey: 'kind',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: FundItem) => FUND_KIND_LABELS[row.kind],
      },
      cell: ({ row }) => FUND_KIND_LABELS[row.original.kind],
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: FundItem) => (row.isActive ? 'Aktif' : 'Nonaktif'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'success' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          'data-fund-code': row.original.code,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Pos ${row.original.name}?`,
          deleteDescription:
            'Pos yang sudah memiliki kategori atau transaksi tidak dapat dihapus.',
          hideDelete: row.original.isSystem,
          items: [
            {
              label: 'Tambah Kategori',
              icon: Plus,
              onClick: () => handlers.onAddCategory(row.original),
            },
            ...(row.original.isSystem
              ? []
              : [
                  {
                    label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
                    icon: Power,
                    onClick: () => handlers.onToggleStatus(row.original),
                  },
                ]),
          ],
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
    },
  ]
}
