import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Eye } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { PayslipSummary } from '../types'

export function createRunPayslipColumns(
  onOpen: (payslip: PayslipSummary) => void,
): DataTableColumnDef<PayslipSummary>[] {
  return [
    {
      id: 'employee',
      header: 'Pegawai',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.employee.displayName ?? '-',
    },
    {
      id: 'username',
      header: 'NIP',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.employee.username,
    },
    {
      id: 'gross',
      header: 'Bruto',
      meta: { align: 'right' },
      cell: ({ row }) => formatRupiah(row.original.gross),
    },
    {
      id: 'deductions',
      header: 'Potongan',
      meta: { align: 'right' },
      cell: ({ row }) => formatRupiah(row.original.deductions),
    },
    {
      id: 'net',
      header: 'Bersih',
      meta: { align: 'right' },
      cell: ({ row }) => formatRupiah(row.original.net),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            size: 'sm',
            variant: 'outline',
            onClick: () => onOpen(row.original),
          },
          () => [h(Eye, { class: 'mr-1.5 size-4' }), 'Lihat Slip'],
        ),
    },
  ]
}
