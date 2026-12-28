import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Check, Pencil, Printer, Send, X } from '@lucide/vue'
import { createPersonColumn } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  CASHIER_DEPOSIT_STATUS_LABELS,
  CASHIER_DEPOSIT_STATUS_VARIANTS,
} from '../../shared/config'
import { rowActionButton } from '../../shared/rowActionButton'
import type { CashierDepositItem, TableColumn } from '../../shared/types'

export function createDepositColumns(options: {
  canCreate: boolean
  canApprove: boolean
  submitPending: boolean
  receivePending: boolean
  onPrint: (deposit: CashierDepositItem) => void
  onEdit: (deposit: CashierDepositItem) => void
  onSubmit: (deposit: CashierDepositItem) => void
  onReceive: (deposit: CashierDepositItem) => void
  onReject: (deposit: CashierDepositItem) => void
}): TableColumn<CashierDepositItem>[] {
  return [
    {
      id: 'depositNumber',
      accessorKey: 'depositNumber',
      header: 'No. Setoran',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.depositNumber),
    },
    {
      id: 'depositDate',
      accessorKey: 'depositDate',
      header: 'Tanggal Setor',
      meta: {
        mobileValue: (row: CashierDepositItem) => formatDate(row.depositDate),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatDate(row.original.depositDate),
        ),
    },
    {
      id: 'documents',
      header: 'Dokumen',
      meta: {
        align: 'right',
        mobileValue: (row: CashierDepositItem) => row.items.length,
      },
      cell: ({ row }) =>
        h('span', { class: 'tabular-nums' }, row.original.items.length),
    },
    {
      id: 'totalAmount',
      accessorKey: 'totalAmount',
      header: 'Total Nominal',
      meta: {
        align: 'right',
        mobileValue: (row: CashierDepositItem) => formatRupiah(row.totalAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalAmount),
        ),
    },
    {
      id: 'note',
      accessorKey: 'note',
      header: 'Catatan',
      meta: { mobileValue: (row: CashierDepositItem) => row.note || '-' },
      cell: ({ row }) =>
        h('span', { class: 'text-muted-foreground' }, row.original.note || '-'),
    },
    createPersonColumn<CashierDepositItem>(
      'submittedByName',
      'Penyetor',
      (row) => row.submittedByName,
    ),
    createPersonColumn<CashierDepositItem>(
      'receivedByName',
      'Penerima',
      (row) => row.receivedByName,
    ),
    {
      id: 'status',
      accessorKey: 'status',
      header: 'Status',
      cell: ({ row }) => {
        const { status, rejectionReason } = row.original
        return h('div', [
          h(
            Badge,
            { variant: CASHIER_DEPOSIT_STATUS_VARIANTS[status] },
            () => CASHIER_DEPOSIT_STATUS_LABELS[status],
          ),
          status === 'REJECTED' &&
            rejectionReason &&
            h('p', { class: 'mt-1 text-xs text-destructive' }, rejectionReason),
        ])
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'right' },
      cell: ({ row }) => {
        const deposit = row.original
        const { id, status } = deposit
        return h(
          'div',
          { class: 'flex flex-wrap items-center justify-end gap-1.5' },
          [
            rowActionButton({
              testId: `print-deposit-button-${id}`,
              label: 'Pengantar',
              icon: Printer,
              onClick: () => options.onPrint(deposit),
            }),
            options.canCreate &&
              (status === 'DRAFT' || status === 'REJECTED') &&
              rowActionButton({
                testId: `edit-deposit-button-${id}`,
                label: 'Revisi',
                icon: Pencil,
                onClick: () => options.onEdit(deposit),
              }),
            options.canCreate &&
              status === 'DRAFT' &&
              rowActionButton({
                testId: `submit-deposit-button-${id}`,
                label: 'Ajukan',
                icon: Send,
                variant: 'default',
                disabled: options.submitPending,
                onClick: () => options.onSubmit(deposit),
              }),
            options.canApprove &&
              status === 'SUBMITTED' && [
                rowActionButton({
                  testId: `receive-deposit-button-${id}`,
                  label: 'Terima',
                  icon: Check,
                  variant: 'default',
                  disabled: options.receivePending,
                  question: {
                    title: `Terima Setoran ${deposit.depositNumber}?`,
                    description: `Pastikan uang ${formatRupiah(deposit.totalAmount)} sudah dihitung. Setoran yang diterima tidak bisa dikembalikan.`,
                  },
                  onClick: () => options.onReceive(deposit),
                }),
                rowActionButton({
                  testId: `reject-deposit-button-${id}`,
                  label: 'Tolak',
                  icon: X,
                  variant: 'destructive',
                  onClick: () => options.onReject(deposit),
                }),
              ],
          ],
        )
      },
    },
  ]
}
