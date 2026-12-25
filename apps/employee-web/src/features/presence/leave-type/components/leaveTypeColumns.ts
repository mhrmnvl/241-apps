import { h } from 'vue'
import { Pencil, Trash2 } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { APPLIES_TO_LABEL, TREATMENT_LABEL, type LeaveType } from '../types'

interface LeaveTypeColumnOptions {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (type: LeaveType) => void
  onDelete: (type: LeaveType) => void
}

export function createLeaveTypeColumns(
  options: LeaveTypeColumnOptions,
): DataTableColumnDef<LeaveType>[] {
  const columns: DataTableColumnDef<LeaveType>[] = [
    {
      id: 'name',
      header: 'Nama',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'treatment',
      header: 'Perlakuan',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const treatment = row.original.treatment
        return h(
          Badge,
          {
            variant: treatment === 'OFFICIAL_DUTY' ? 'outline' : 'secondary',
          },
          () => TREATMENT_LABEL[treatment],
        )
      },
    },
    {
      id: 'appliesTo',
      header: 'Berlaku Untuk',
      meta: { align: 'center' },
      cell: ({ row }) => APPLIES_TO_LABEL[row.original.appliesTo],
    },
    {
      id: 'requiresDocument',
      header: 'Surat Pendukung',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.requiresDocument ? 'default' : 'outline' },
          () => (row.original.requiresDocument ? 'Wajib' : 'Tidak'),
        ),
    },
    {
      id: 'consumesQuota',
      header: 'Kuota',
      meta: { align: 'center' },
      cell: ({ row }) =>
        row.original.consumesQuota
          ? `${row.original.annualQuota ?? 0} hari`
          : '-',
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
        const type = row.original
        const items = [
          ...(options.canUpdate
            ? [
                {
                  label: 'Ubah',
                  icon: Pencil,
                  onClick: () => options.onEdit(type),
                },
              ]
            : []),
          ...(options.canDelete
            ? [
                {
                  label: 'Hapus',
                  icon: Trash2,
                  destructive: true,
                  onClick: () => options.onDelete(type),
                },
              ]
            : []),
        ]
        return h(ActionCell, { hideEdit: true, hideDelete: true, items })
      },
    })
  }

  return columns
}
