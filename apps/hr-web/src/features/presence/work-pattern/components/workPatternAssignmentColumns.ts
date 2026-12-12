import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { WorkPatternAssignment } from '../types'

function formatDate(value: string): string {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return date.toLocaleDateString('id-ID', {
    day: 'numeric',
    month: 'short',
    year: 'numeric',
  })
}

export function createCurrentAssignmentColumns(): DataTableColumnDef<WorkPatternAssignment>[] {
  return [
    {
      id: 'holder',
      header: 'Pegawai',
      meta: { align: 'left' },
      cell: ({ row }) =>
        row.original.holder.displayName ?? row.original.holder.identifier,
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
        row.original.holder.displayName ?? row.original.holder.identifier,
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
      cell: ({ row }) =>
        row.original.effectiveTo ? formatDate(row.original.effectiveTo) : '-',
    },
  ]
}
