import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { PersisSubjectState, PersisSubjectStatusDto } from '../types'

const STATE: Record<
  PersisSubjectState,
  { label: string; variant: 'success' | 'warning' | 'outline' }
> = {
  ready: { label: 'Siap', variant: 'success' },
  incomplete: { label: 'Belum lengkap', variant: 'warning' },
  unmapped: { label: 'Tidak dipetakan', variant: 'outline' },
}

export const persisSubjectColumns: DataTableColumnDef<PersisSubjectStatusDto>[] =
  [
    {
      accessorKey: 'persisName',
      header: 'Mapel PERSIS',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'sourceSubject',
      header: 'Sumber',
      meta: { align: 'left', mobileLabel: 'Sumber' },
      cell: ({ row }) => row.original.sourceSubject ?? '-',
    },
    {
      accessorKey: 'teacher',
      header: 'Guru',
      meta: { align: 'left', mobileLabel: 'Guru' },
      cell: ({ row }) => row.original.teacher ?? '-',
    },
    {
      accessorKey: 'scored',
      header: 'Nilai',
      size: 96,
      meta: { align: 'center', mobileLabel: 'Nilai' },
      cell: ({ row }) => `${row.original.scored}/${row.original.total}`,
    },
    {
      accessorKey: 'state',
      header: 'Status',
      size: 144,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: PersisSubjectStatusDto) => STATE[row.state].label,
      },
      cell: ({ row }) => {
        const { label, variant } = STATE[row.original.state]
        return h(Badge, { variant }, () => label)
      },
    },
  ]
