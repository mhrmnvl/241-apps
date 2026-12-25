import {
  formatMonthYear,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Eye } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { RUN_KIND_LABEL, RUN_STATUS_LABEL, type PayrollRun } from '../types'

export function createPayrollRunColumns(
  onViewDetail: (run: PayrollRun) => void,
): DataTableColumnDef<PayrollRun>[] {
  return [
    {
      id: 'period',
      header: 'Periode',
      meta: { align: 'left' },
      cell: ({ row }) => {
        const run = row.original
        return h('div', { class: 'font-medium' }, [
          formatMonthYear(run.year, run.month),
          run.sequence > 1
            ? h(
                'span',
                { class: 'ml-1.5 text-xs text-muted-foreground' },
                `#${run.sequence}`,
              )
            : null,
        ])
      },
    },
    {
      id: 'kind',
      header: 'Jenis',
      meta: { align: 'left' },
      cell: ({ row }) => RUN_KIND_LABEL[row.original.kind],
    },
    {
      id: 'employeeCount',
      header: 'Pegawai',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.totals.employeeCount,
    },
    {
      id: 'netTotal',
      header: 'Total Bersih',
      meta: { align: 'right' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium' },
          formatRupiah(row.original.totals.net),
        ),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const status = row.original.status
        const variant =
          status === 'APPROVED'
            ? 'default'
            : status === 'SUBMITTED'
              ? 'outline'
              : 'secondary'
        return h(Badge, { variant }, () => RUN_STATUS_LABEL[status])
      },
    },
    {
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const run = row.original
        return h(
          Button,
          { size: 'sm', variant: 'outline', onClick: () => onViewDetail(run) },
          () => [h(Eye, { class: 'mr-1.5 size-4' }), 'Lihat Detail'],
        )
      },
    },
  ]
}
