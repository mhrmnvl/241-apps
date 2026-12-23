import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDateTime } from '@mts241alikhlash/web-shared/utils/format'
import { Badge } from '@mts241alikhlash/ui/badge'
import { h } from 'vue'
import StatusBadge from '../../shared/components/StatusBadge.vue'
import {
  PAYMENT_STATUS_LABELS,
  PAYMENT_STATUS_VARIANTS,
} from '../../shared/constants'
import type { ApplicationSummaryDto } from '../types'

export function buildApplicationColumns(): TableColumn<ApplicationSummaryDto>[] {
  return [
    {
      accessorKey: 'registrationNumber',
      header: 'No. Pendaftaran',
      meta: { strong: true },
    },
    {
      accessorKey: 'fullName',
      header: 'Nama Lengkap',
      meta: { strong: true },
    },
    {
      id: 'wave',
      header: 'Gelombang',
      cell: ({ row }) => row.original.wave.name,
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => h(StatusBadge, { status: row.original.status }),
    },
    {
      id: 'payment',
      header: 'Pembayaran',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const status = row.original.payment?.status ?? 'UNPAID'
        return h(
          Badge,
          { variant: PAYMENT_STATUS_VARIANTS[status] },
          () => PAYMENT_STATUS_LABELS[status],
        )
      },
    },
    {
      id: 'submittedAt',
      header: 'Tgl Kirim',
      meta: { mobile: 'hide' },
      cell: ({ row }) =>
        formatDateTime(row.original.submittedAt ?? row.original.createdAt),
    },
  ]
}
