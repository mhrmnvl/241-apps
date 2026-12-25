import { h } from 'vue'
import { Pencil, Trash2 } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { COMPONENT_TYPE_LABEL, DRIVER_LABEL } from '../../shared/labels'
import type { SalaryComponent } from '../types'

interface SalaryComponentColumnOptions {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (component: SalaryComponent) => void
  onRemove: (component: SalaryComponent) => void
}

export function createSalaryComponentColumns(
  options: SalaryComponentColumnOptions,
): DataTableColumnDef<SalaryComponent>[] {
  const columns: DataTableColumnDef<SalaryComponent>[] = [
    {
      id: 'code',
      header: 'Kode',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'text-sm text-muted-foreground' },
          row.original.code,
        ),
    },
    {
      id: 'name',
      header: 'Nama',
      meta: { align: 'left' },
      cell: ({ row }) => h('span', { class: 'font-medium' }, row.original.name),
    },
    {
      id: 'type',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant:
              row.original.type === 'DEDUCTION' ? 'destructive' : 'secondary',
          },
          () => COMPONENT_TYPE_LABEL[row.original.type],
        ),
    },
    {
      id: 'driver',
      header: 'Dasar Perhitungan',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const driver = row.original.driver
        return driver ? DRIVER_LABEL[driver] : 'Tetap'
      },
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
  ]

  if (options.canUpdate || options.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        const items = [
          ...(options.canUpdate
            ? [
                {
                  label: 'Ubah Komponen',
                  icon: Pencil,
                  onClick: () => options.onEdit(item),
                },
              ]
            : []),
          ...(options.canDelete
            ? [
                {
                  label: 'Hapus Komponen',
                  icon: Trash2,
                  destructive: true,
                  onClick: () => options.onRemove(item),
                },
              ]
            : []),
        ]
        return h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items,
        })
      },
    })
  }

  return columns
}
