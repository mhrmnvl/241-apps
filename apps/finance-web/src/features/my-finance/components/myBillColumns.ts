import { h } from 'vue'
import { Eye } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { BILL_STATUS_LABELS } from '@/features/finance/shared/config'
import {
  formatAccountingDate,
  formatRupiah,
} from '@/features/finance/shared/format'
import type {
  StudentBillItem,
  TableColumn,
} from '@/features/finance/shared/types'
import {
  classifyInstallmentSchedule,
  formatMyBillPeriod,
} from '../services/myFinanceService'
import {
  formatBillItemsSummary,
  renderBillItemsCell,
  renderBillStatusBadge,
  renderRupiahCell,
  renderScheduleBadge,
  SCHEDULE_LABELS,
} from './myBillColumnRenderers'

export function createMyBillColumns(options: {
  onView: (row: StudentBillItem) => void
}): TableColumn<StudentBillItem>[] {
  return [
    {
      id: 'billNumber',
      accessorKey: 'billNumber',
      header: 'No. Tagihan',
      meta: { strong: true, mobile: 'title', sortable: true },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.billNumber),
    },
    {
      id: 'schedule',
      header: 'Jadwal Cicilan',
      meta: {
        align: 'center',
        mobileLabel: 'Jadwal Cicilan',
        mobileValue: (row: StudentBillItem) =>
          SCHEDULE_LABELS[classifyInstallmentSchedule(row)],
      },
      cell: ({ row }) => renderScheduleBadge(row.original),
    },
    {
      id: 'period',
      header: 'Jenis / Periode',
      meta: {
        mobileLabel: 'Jenis / Periode',
        mobileValue: (row: StudentBillItem) => formatMyBillPeriod(row),
      },
      cell: ({ row }) => formatMyBillPeriod(row.original),
    },
    {
      id: 'dueDate',
      accessorKey: 'dueDate',
      header: 'Jatuh Tempo',
      meta: {
        sortable: true,
        mobileLabel: 'Jatuh Tempo',
        mobileValue: (row: StudentBillItem) =>
          formatAccountingDate(row.dueDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.dueDate),
        ),
    },
    {
      id: 'items',
      header: 'Komponen Biaya',
      meta: {
        mobileLabel: 'Komponen Biaya',
        mobileValue: (row: StudentBillItem) => formatBillItemsSummary(row),
      },
      cell: ({ row }) => renderBillItemsCell(row.original),
    },
    {
      id: 'totalAmount',
      accessorKey: 'totalAmount',
      header: 'Total',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total',
        mobileValue: (row: StudentBillItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) => renderRupiahCell(row.original.totalAmount),
    },
    {
      id: 'paidAmount',
      accessorKey: 'paidAmount',
      header: 'Dibayar',
      meta: {
        align: 'right',
        mobileLabel: 'Dibayar',
        mobileValue: (row: StudentBillItem) => formatRupiah(row.paidAmount),
      },
      cell: ({ row }) => renderRupiahCell(row.original.paidAmount),
    },
    {
      id: 'remainingAmount',
      accessorKey: 'remainingAmount',
      header: 'Sisa Tagihan',
      meta: {
        align: 'right',
        mobileLabel: 'Sisa Tagihan',
        mobileValue: (row: StudentBillItem) =>
          formatRupiah(row.remainingAmount),
      },
      cell: ({ row }) => renderRupiahCell(row.original.remainingAmount, true),
    },
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: StudentBillItem) => BILL_STATUS_LABELS[row.status],
      },
      cell: ({ row }) => renderBillStatusBadge(row.original),
    },
    {
      id: 'actions',
      header: 'Rincian',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            'data-testid': `my-bill-detail-button-${row.original.id}`,
            onClick: () => options.onView(row.original),
          },
          () => [h(Eye, { 'aria-hidden': 'true' }), 'Detail'],
        ),
    },
  ]
}
