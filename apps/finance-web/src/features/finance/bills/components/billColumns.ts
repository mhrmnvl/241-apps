import { h } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import {
  BILL_STATUS_LABELS,
  BILL_STATUS_VARIANTS,
  PAYER_KIND_LABELS,
} from '../../shared/config'
import {
  formatAccountingDate,
  formatMonthLabel,
  formatRupiah,
} from '../../shared/format'
import type { StudentBillItem, TableColumn } from '../../shared/types'
import { createBillActionColumn } from './billActionColumn'

function renderStatusBadge(row: StudentBillItem) {
  const badge = h(
    Badge,
    { variant: BILL_STATUS_VARIANTS[row.status] },
    () => BILL_STATUS_LABELS[row.status],
  )
  if (!row.voidReason) return badge
  return h(TooltipProvider, null, () =>
    h(Tooltip, null, {
      default: () => [
        h(TooltipTrigger, { asChild: true }, () => badge),
        h(TooltipContent, null, () => row.voidReason),
      ],
    }),
  )
}

function formatBillPeriod(row: StudentBillItem): string {
  if (row.periodYear && row.periodMonth) {
    return formatMonthLabel(row.periodYear, row.periodMonth)
  }
  if (row.isOpeningBalance) return 'Saldo Awal'
  if (row.feePackageId) return 'Paket PPDB'
  return 'Insidental'
}

export function createBillColumns(options: {
  onView: (row: StudentBillItem) => void
  canPay?: boolean
  onPay?: (row: StudentBillItem) => void
  gradeByUserId?: ReadonlyMap<string, string>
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
      id: 'payerNameSnapshot',
      accessorKey: 'payerNameSnapshot',
      header: 'Pembayar',
      meta: {
        mobileLabel: 'Pembayar',
        mobileValue: (row: StudentBillItem) =>
          `${row.payerNameSnapshot} (${row.payerCodeSnapshot})`,
      },
      cell: ({ row }) => {
        const gradeName = options.gradeByUserId?.get(row.original.payerUserId)
        const metaParts = [
          row.original.payerCodeSnapshot,
          ...(gradeName ? [gradeName] : []),
          PAYER_KIND_LABELS[row.original.payerKind],
        ]
        return h('div', { class: 'flex flex-col' }, [
          h('span', row.original.payerNameSnapshot),
          h(
            'span',
            { class: 'text-control text-muted-foreground tabular-nums' },
            metaParts.join(' · '),
          ),
        ])
      },
    },
    {
      id: 'period',
      header: 'Periode / Jenis',
      meta: { mobileLabel: 'Periode / Jenis', mobileValue: formatBillPeriod },
      cell: ({ row }) => formatBillPeriod(row.original),
    },
    {
      id: 'issueDate',
      accessorKey: 'issueDate',
      header: 'Tgl Terbit',
      meta: {
        sortable: true,
        mobileLabel: 'Tgl Terbit',
        mobileValue: (row: StudentBillItem) =>
          formatAccountingDate(row.issueDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.issueDate),
        ),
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
      id: 'totalAmount',
      accessorKey: 'totalAmount',
      header: 'Total',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total',
        mobileValue: (row: StudentBillItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalAmount),
        ),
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
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.remainingAmount),
        ),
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
      cell: ({ row }) => renderStatusBadge(row.original),
    },
    createBillActionColumn(options),
  ]
}
