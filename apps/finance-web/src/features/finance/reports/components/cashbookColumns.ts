import { h } from 'vue'
import { JOURNAL_SOURCE_TYPE_LABELS } from '../../shared/config'
import { formatAccountingDate, formatRupiah } from '../../shared/format'
import type { CashbookEntry, TableColumn } from '../../shared/types'

export function createCashbookColumns(options?: {
  showFundColumn?: boolean
}): TableColumn<CashbookEntry>[] {
  const showFund = options?.showFundColumn ?? true
  const columns: TableColumn<CashbookEntry>[] = [
    {
      id: 'entryNumber',
      accessorKey: 'entryNumber',
      header: 'No. Bukti',
      meta: {
        strong: true,
        mobile: 'title',
        sortable: true,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          row.original.entryNumber,
        ),
    },
    {
      id: 'entryDate',
      accessorKey: 'entryDate',
      header: 'Tanggal',
      meta: {
        sortable: true,
        mobileLabel: 'Tanggal',
        mobileValue: (row: CashbookEntry) =>
          formatAccountingDate(row.entryDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatAccountingDate(row.original.entryDate),
        ),
    },
    {
      id: 'cashAccountName',
      accessorKey: 'cashAccountName',
      header: 'Akun Kas',
      meta: {
        sortable: true,
        mobileLabel: 'Akun Kas',
        mobileValue: (row: CashbookEntry) => row.cashAccountName,
      },
      cell: ({ row }) => row.original.cashAccountName,
    },
  ]

  if (showFund) {
    columns.push({
      id: 'fundName',
      accessorFn: (row: CashbookEntry) => row.fundName ?? '-',
      header: 'Pos Dana',
      meta: {
        sortable: true,
        mobileLabel: 'Pos Dana',
        mobileValue: (row: CashbookEntry) => row.fundName ?? '-',
      },
      cell: ({ row }) => row.original.fundName ?? '-',
    })
  }

  columns.push(
    {
      id: 'categoryName',
      accessorFn: (row: CashbookEntry) =>
        row.categoryName ?? JOURNAL_SOURCE_TYPE_LABELS[row.sourceType],
      header: 'Kategori / Sumber',
      meta: {
        sortable: true,
        mobileLabel: 'Kategori',
        mobileValue: (row: CashbookEntry) =>
          row.categoryName ?? JOURNAL_SOURCE_TYPE_LABELS[row.sourceType],
      },
      cell: ({ row }) =>
        row.original.categoryName ??
        JOURNAL_SOURCE_TYPE_LABELS[row.original.sourceType],
    },
    {
      id: 'description',
      accessorKey: 'description',
      header: 'Uraian',
      meta: {
        truncate: true,
        mobileLabel: 'Uraian',
        mobileValue: (row: CashbookEntry) => row.description,
      },
      cell: ({ row }) => row.original.description,
    },
    {
      id: 'debit',
      accessorKey: 'debit',
      header: 'Debit',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Debit',
        mobileValue: (row: CashbookEntry) =>
          row.debit > 0 ? formatRupiah(row.debit) : '-',
      },
      cell: ({ row }) =>
        h(
          'span',
          {
            class:
              row.original.debit > 0
                ? 'font-medium text-success tabular-nums whitespace-nowrap'
                : 'text-muted-foreground tabular-nums whitespace-nowrap',
          },
          row.original.debit > 0 ? formatRupiah(row.original.debit) : '-',
        ),
    },
    {
      id: 'credit',
      accessorKey: 'credit',
      header: 'Kredit',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Kredit',
        mobileValue: (row: CashbookEntry) =>
          row.credit > 0 ? formatRupiah(row.credit) : '-',
      },
      cell: ({ row }) =>
        h(
          'span',
          {
            class:
              row.original.credit > 0
                ? 'font-medium text-destructive tabular-nums whitespace-nowrap'
                : 'text-muted-foreground tabular-nums whitespace-nowrap',
          },
          row.original.credit > 0 ? formatRupiah(row.original.credit) : '-',
        ),
    },
    {
      id: 'runningBalance',
      accessorKey: 'runningBalance',
      header: 'Saldo',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Saldo',
        mobileValue: (row: CashbookEntry) => formatRupiah(row.runningBalance),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.runningBalance),
        ),
    },
  )

  return columns
}
