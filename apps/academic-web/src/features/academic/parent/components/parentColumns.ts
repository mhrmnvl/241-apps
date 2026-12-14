import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { DataTableColumnDef } from '@/shared/table'
import { formatIndonesianDate } from '@/shared/time'
import {
  getIncomeRangeLabel,
  type Parent,
  type ParentColumnActions,
} from '../types'

export function createParentColumns(
  actions: ParentColumnActions,
): DataTableColumnDef<Parent>[] {
  const columns: DataTableColumnDef<Parent>[] = [
    {
      id: 'name',
      header: 'Nama',
      cell: ({ row }) => h('div', { class: 'font-medium' }, row.original.name),
    },
    {
      id: 'nik',
      header: 'NIK',
      cell: ({ row }) => h('code', { class: 'text-xs' }, row.original.nik),
    },
    {
      id: 'birthPlaceDate',
      header: 'Tempat, Tgl Lahir',
      cell: ({ row }) =>
        h(
          'div',
          `${row.original.birthPlace}, ${formatIndonesianDate(row.original.birthDate, 'short')}`,
        ),
    },
    {
      id: 'phone',
      header: 'Telepon',
      cell: ({ row }) => h('div', row.original.phone ?? '-'),
    },
    {
      id: 'occupation',
      header: 'Pekerjaan',
      cell: ({ row }) => h('div', row.original.occupation?.name ?? '-'),
    },
    {
      id: 'income',
      header: 'Penghasilan',
      cell: ({ row }) => h('div', getIncomeRangeLabel(row.original.income)),
    },
    {
      id: 'children',
      header: 'Anak',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(Badge, { variant: 'secondary' }, () =>
          String(row.original._count?.studentParents ?? 0),
        ),
    },
  ]

  if (actions.showActions !== false) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: actions.canUpdate === false,
          hideDelete: actions.canDelete === false,
          deleteTitle: 'Hapus Data Orang Tua?',
          deleteDescription:
            'Data orang tua ini akan dihapus secara permanen dari sistem.',
          onEdit: () => actions.onEdit?.(item),
          onDelete: (callbacks: {
            closeAlert: () => void
            setLoading: (v: boolean) => void
          }) => actions.onDelete?.(item, callbacks),
        })
      },
    })
  }

  return columns
}
