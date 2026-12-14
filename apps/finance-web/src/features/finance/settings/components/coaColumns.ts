import { h } from 'vue'
import { Power } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { ACCOUNT_TYPE_LABELS, NORMAL_BALANCE_LABELS } from '../../shared/config'
import type { AccountItem, TableColumn } from '../../shared/types'

export interface CoaColumnOptions {
  onEdit: (account: AccountItem) => void
  onToggleStatus: (account: AccountItem) => void
  onDelete: (account: AccountItem) => Promise<void>
}

export function createCoaColumns(
  options: CoaColumnOptions,
): TableColumn<AccountItem>[] {
  return [
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: {
        align: 'left',
        mobileLabel: 'Kode',
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums font-medium' }, row.original.code),
    },
    {
      accessorKey: 'name',
      header: 'Nama Akun',
      meta: {
        strong: true,
        mobile: 'title',
      },
    },
    {
      accessorKey: 'type',
      header: 'Tipe',
      meta: {
        align: 'center',
        mobileLabel: 'Tipe',
        mobileValue: (row: AccountItem) => ACCOUNT_TYPE_LABELS[row.type],
      },
      cell: ({ row }) => ACCOUNT_TYPE_LABELS[row.original.type],
    },
    {
      accessorKey: 'normalBalance',
      header: 'Saldo Normal',
      meta: {
        align: 'center',
        mobileLabel: 'Saldo Normal',
        mobileValue: (row: AccountItem) =>
          NORMAL_BALANCE_LABELS[row.normalBalance],
      },
      cell: ({ row }) => NORMAL_BALANCE_LABELS[row.original.normalBalance],
    },
    {
      accessorKey: 'isPosting',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: AccountItem) =>
          row.isPosting ? 'Posting' : 'Header',
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isPosting ? 'info' : 'secondary' },
          () => (row.original.isPosting ? 'Posting' : 'Header'),
        ),
    },
    {
      accessorKey: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: AccountItem) =>
          row.isActive ? 'Aktif' : 'Nonaktif',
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
          'data-coa-code': row.original.code,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus Akun ${row.original.code}?`,
          deleteDescription:
            'Akun yang memiliki turunan, akun kas, kategori, atau jurnal tidak dapat dihapus.',
          hideDelete: row.original.isSystem,
          items: row.original.isSystem
            ? []
            : [
                {
                  label: row.original.isActive ? 'Nonaktifkan' : 'Aktifkan',
                  icon: Power,
                  onClick: () => options.onToggleStatus(row.original),
                },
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
