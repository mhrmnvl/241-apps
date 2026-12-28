import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Check, X } from '@lucide/vue'
import { ConfirmButton, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { STATUS_LABEL, STATUS_VARIANT, type LeaveRequest } from '../types'

export function createLeaveApprovalColumns(
  onApprove: (id: string) => void,
  onReject: (id: string) => void,
  isSaving: boolean,
  currentUserId: string | null,
): DataTableColumnDef<LeaveRequest>[] {
  return [
    {
      id: 'requester',
      header: 'Pemohon',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium' },
          row.original.requester.displayName ?? row.original.requesterId,
        ),
    },
    {
      id: 'leaveType',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.leaveType.name,
    },
    {
      id: 'dates',
      header: 'Tanggal',
      meta: { align: 'center' },
      cell: ({ row }) =>
        `${formatDate(row.original.startDate)} – ${formatDate(row.original.endDate)} (${row.original.workingDayCount} hari)`,
    },
    {
      id: 'reason',
      header: 'Alasan',
      meta: { align: 'left' },
      cell: ({ row }) => row.original.reason,
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: STATUS_VARIANT[row.original.status] },
          () => STATUS_LABEL[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const req = row.original
        if (req.status !== 'PENDING') return null
        if (currentUserId && req.requesterId === currentUserId) {
          return h(Badge, { variant: 'outline' }, () => 'Pengajuan Anda')
        }
        return h('div', { class: 'flex items-center justify-center gap-1.5' }, [
          h(
            ConfirmButton,
            {
              size: 'sm',
              variant: 'outline',
              disabled: isSaving,
              title: 'Setujui Pengajuan?',
              description:
                'Hari yang diajukan langsung tercatat di kehadiran pegawai. Persetujuan tidak bisa ditarik kembali.',
              confirmLabel: 'Setujui',
              onConfirm: () => onApprove(req.id),
            },
            () => [h(Check, { class: 'mr-1 size-4' }), 'Setujui Pengajuan'],
          ),
          h(
            Button,
            {
              size: 'sm',
              variant: 'outline',
              class: 'text-destructive',
              disabled: isSaving,
              onClick: () => onReject(req.id),
            },
            () => [h(X, { class: 'mr-1 size-4' }), 'Tolak Pengajuan'],
          ),
        ])
      },
    },
  ]
}
