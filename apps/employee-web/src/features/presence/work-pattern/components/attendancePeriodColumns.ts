import { h } from 'vue'
import { Lock } from '@lucide/vue'
import { ConfirmButton, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { AttendancePeriodRow } from '../types'

export function createAttendancePeriodColumns(
  canClose: boolean,
  year: number,
  onClosePeriod: (month: number) => void,
): DataTableColumnDef<AttendancePeriodRow>[] {
  const columns: DataTableColumnDef<AttendancePeriodRow>[] = [
    {
      id: 'label',
      header: 'Bulan',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h('span', { class: 'font-medium' }, row.original.label),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const isClosed = row.original.status === 'CLOSED'
        return h(Badge, { variant: isClosed ? 'secondary' : 'outline' }, () =>
          isClosed ? 'Ditutup' : 'Terbuka',
        )
      },
    },
  ]

  if (canClose) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        if (row.original.status === 'CLOSED') return null
        return h(
          ConfirmButton,
          {
            size: 'sm',
            variant: 'outline',
            title: `Tutup Kehadiran ${row.original.label} ${year}?`,
            description:
              'Kehadiran pegawai di bulan ini dikunci dan tidak bisa dibuka lagi. Pastikan semua koreksi sudah selesai.',
            confirmLabel: 'Tutup Periode',
            onConfirm: () => onClosePeriod(row.original.month),
          },
          () => [h(Lock, { class: 'mr-1.5 size-4' }), 'Tutup Periode'],
        )
      },
    })
  }

  return columns
}
