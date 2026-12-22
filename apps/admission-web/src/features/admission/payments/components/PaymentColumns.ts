import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { Check, Eye, RotateCcw, X } from '@lucide/vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { h } from 'vue'
import {
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { PreviewableFile } from '../../shared/types'
import type { PaymentQueueRowDto } from '../types'

interface PaymentColumnCallbacks {
  canVerify: boolean
  acting: boolean
  onPreview: (file: PreviewableFile) => void
  onVerify: (row: PaymentQueueRowDto) => void
  onReject: (row: PaymentQueueRowDto) => void
  onCancel: (row: PaymentQueueRowDto) => void
}

export function buildPaymentColumns(
  cb: PaymentColumnCallbacks,
): TableColumn<PaymentQueueRowDto>[] {
  return [
    {
      accessorKey: 'applicantName',
      header: 'Pendaftar',
      meta: { strong: true },
      cell: ({ row }) =>
        h('div', { class: 'space-y-0.5' }, [
          h('p', {}, row.original.applicantName),
          h(
            'p',
            { class: 'text-xs text-muted-foreground' },
            `${row.original.registrationNumber} · ${row.original.waveName}`,
          ),
        ]),
    },
    {
      id: 'amount',
      header: 'Nominal',
      cell: ({ row }) => formatRupiah(row.original.amount),
    },
    {
      id: 'sender',
      header: 'Transfer',
      cell: ({ row }) =>
        h('div', { class: 'space-y-0.5 text-xs' }, [
          h(
            'p',
            {},
            [row.original.bankName, row.original.senderAccountName]
              .filter(Boolean)
              .join(' · ') || '-',
          ),
          h(
            'p',
            { class: 'text-muted-foreground' },
            formatDate(row.original.transferDate),
          ),
        ]),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: PAYMENT_STATUS_VARIANTS[row.original.status] },
          () => PAYMENT_STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        h('div', { class: 'flex flex-wrap justify-end gap-1' }, [
          row.original.proofFile
            ? h(
                Button,
                {
                  variant: 'outline',
                  size: 'sm',
                  onClick: () =>
                    row.original.proofFile &&
                    cb.onPreview({
                      id: row.original.proofFile.id,
                      originalName: row.original.proofFile.originalName,
                      mimeType: row.original.proofFile.mimeType,
                    }),
                },
                () => [h(Eye, { class: 'size-3.5' }), 'Bukti'],
              )
            : null,
          cb.canVerify && row.original.status === 'PENDING'
            ? h(
                Button,
                {
                  size: 'sm',
                  disabled: cb.acting,
                  onClick: () => cb.onVerify(row.original),
                },
                () => [h(Check, { class: 'size-3.5' }), 'Verifikasi'],
              )
            : null,
          cb.canVerify && row.original.status === 'PENDING'
            ? h(
                Button,
                {
                  variant: 'destructive',
                  size: 'sm',
                  disabled: cb.acting,
                  onClick: () => cb.onReject(row.original),
                },
                () => [h(X, { class: 'size-3.5' }), 'Tolak'],
              )
            : null,
          cb.canVerify && row.original.status === 'VERIFIED'
            ? h(
                Button,
                {
                  variant: 'outline',
                  size: 'sm',
                  disabled: cb.acting,
                  onClick: () => cb.onCancel(row.original),
                },
                () => [h(RotateCcw, { class: 'size-3.5' }), 'Batalkan'],
              )
            : null,
        ]),
    },
  ]
}
