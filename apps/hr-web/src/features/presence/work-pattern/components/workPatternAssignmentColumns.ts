import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { WorkPatternAssignment } from '../types'

export function createCurrentAssignmentColumns(): DataTableColumnDef<WorkPatternAssignment>[] {
  return [
    {
      id: 'holder',
      header: 'Pegawai',
      meta: { align: 'left' },
      cell: ({ row }) =>
        row.original.holder.displayName ?? row.original.holder.username,
    },
    {
      id: 'patternName',
      header: 'Pola Kerja',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.patternName,
    },
    {
      id: 'effectiveFrom',
      header: 'Berlaku Mulai',
      meta: { align: 'center' },
      cell: ({ row }) => formatDate(row.original.effectiveFrom),
    },
  ]
}

export function createHistoryAssignmentColumns(): DataTableColumnDef<WorkPatternAssignment>[] {
  return [
    {
      id: 'holder',
      header: 'Pegawai',
      meta: { align: 'left' },
      cell: ({ row }) =>
        row.original.holder.displayName ?? row.original.holder.username,
    },
    {
      id: 'patternName',
      header: 'Pola Kerja',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.patternName,
    },
    {
      id: 'effectiveFrom',
      header: 'Tgl Mulai',
      meta: { align: 'center' },
      cell: ({ row }) => formatDate(row.original.effectiveFrom),
    },
    {
      id: 'effectiveTo',
      header: 'Tgl Selesai',
      meta: { align: 'center' },
      cell: ({ row }) => formatDate(row.original.effectiveTo),
    },
  ]
}
