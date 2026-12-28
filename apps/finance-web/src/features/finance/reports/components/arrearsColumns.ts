import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { CreditCard, Eye, MessageCircle } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { PAYER_KIND_LABELS } from '../../shared/config'
import type { ArrearsPayerItem, TableColumn } from '../../shared/types'
import { buildArrearsWhatsAppUrl } from '../../shared/whatsapp'

export function createArrearsColumns(options: {
  onView: (row: ArrearsPayerItem) => void
  canPay?: boolean
  onPay?: (row: ArrearsPayerItem) => void
}): TableColumn<ArrearsPayerItem>[] {
  return [
    {
      id: 'payerName',
      accessorKey: 'payerName',
      header: 'Nama Pembayar',
      meta: {
        strong: true,
        mobile: 'title',
        sortable: true,
      },
      cell: ({ row }) => {
        const subParts = [row.original.payerCode]
        const group = row.original.gradeName ?? row.original.waveName
        if (group) subParts.push(group)
        return h('div', { class: 'flex flex-col' }, [
          h('span', row.original.payerName),
          h(
            'span',
            { class: 'text-control text-muted-foreground tabular-nums' },
            subParts.join(' · '),
          ),
        ])
      },
    },
    {
      id: 'payerKind',
      accessorKey: 'payerKind',
      header: 'Kategori',
      meta: {
        align: 'center',
        sortable: true,
        mobileLabel: 'Kategori',
        mobileValue: (row: ArrearsPayerItem) =>
          PAYER_KIND_LABELS[row.payerKind],
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: 'outline' },
          () => PAYER_KIND_LABELS[row.original.payerKind],
        ),
    },
    {
      id: 'openBillCount',
      accessorKey: 'openBillCount',
      header: 'Tagihan Terbuka',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Tagihan Terbuka',
        mobileValue: (row: ArrearsPayerItem) => `${row.openBillCount} tagihan`,
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          `${row.original.openBillCount} tagihan`,
        ),
    },
    {
      id: 'runningInstallmentRemaining',
      accessorKey: 'runningInstallmentRemaining',
      header: 'Cicilan Berjalan',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Cicilan Berjalan',
        mobileValue: (row: ArrearsPayerItem) =>
          formatRupiah(row.runningInstallmentRemaining),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.runningInstallmentRemaining),
        ),
    },
    {
      id: 'overdueAmount',
      accessorKey: 'overdueAmount',
      header: 'Menunggak',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Menunggak',
        mobileValue: (row: ArrearsPayerItem) => formatRupiah(row.overdueAmount),
      },
      cell: ({ row }) =>
        h(
          'span',
          {
            class:
              row.original.overdueAmount > 0
                ? 'font-semibold text-destructive tabular-nums whitespace-nowrap'
                : 'text-muted-foreground tabular-nums whitespace-nowrap',
          },
          formatRupiah(row.original.overdueAmount),
        ),
    },
    {
      id: 'totalRemaining',
      accessorKey: 'totalRemaining',
      header: 'Total Sisa',
      meta: {
        align: 'right',
        sortable: true,
        mobileLabel: 'Total Sisa',
        mobileValue: (row: ArrearsPayerItem) =>
          formatRupiah(row.totalRemaining),
      },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-semibold tabular-nums whitespace-nowrap' },
          formatRupiah(row.original.totalRemaining),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const waUrl = buildArrearsWhatsAppUrl({
          payerName: row.original.payerName,
          payerCode: row.original.payerCode,
          groupLabel: row.original.gradeName ?? row.original.waveName,
          openBillCount: row.original.openBillCount,
          overdueAmount: row.original.overdueAmount,
          totalRemaining: row.original.totalRemaining,
        })
        return h('div', { class: 'inline-flex items-center gap-1' }, [
          h(
            Button,
            {
              type: 'button',
              variant: 'outline',
              size: 'sm',
              'data-testid': `arrears-detail-button-${row.original.payerUserId}`,
              onClick: (event: Event) => {
                event.stopPropagation()
                options.onView(row.original)
              },
            },
            () => [h(Eye, { 'aria-hidden': 'true' }), 'Detail'],
          ),
          options.canPay && options.onPay && row.original.totalRemaining > 0
            ? h(
                Button,
                {
                  type: 'button',
                  variant: 'outline',
                  size: 'sm',
                  'data-testid': `arrears-pay-button-${row.original.payerUserId}`,
                  onClick: (event: Event) => {
                    event.stopPropagation()
                    options.onPay?.(row.original)
                  },
                },
                () => [h(CreditCard, { 'aria-hidden': 'true' }), 'Bayar'],
              )
            : null,
          row.original.totalRemaining > 0
            ? h(
                Button,
                {
                  as: 'a',
                  href: waUrl,
                  target: '_blank',
                  rel: 'noopener noreferrer',
                  variant: 'outline',
                  size: 'sm',
                  'aria-label': `Kirim info tunggakan WhatsApp untuk ${row.original.payerName}`,
                  'data-testid': `arrears-wa-button-${row.original.payerUserId}`,
                  onClick: (event: Event) => {
                    event.stopPropagation()
                  },
                },
                () => [h(MessageCircle, { 'aria-hidden': 'true' }), 'WA'],
              )
            : null,
        ])
      },
    },
  ]
}
