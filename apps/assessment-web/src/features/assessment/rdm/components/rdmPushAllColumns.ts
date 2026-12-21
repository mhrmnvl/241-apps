import { h } from 'vue'
import { Eye } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { RdmPushStatus, RdmPushStatusRowDto } from '../types'

type StatusVariant =
  'success' | 'destructive' | 'outline' | 'info' | 'secondary'

const STATUS: Record<RdmPushStatus, { label: string; variant: StatusVariant }> =
  {
    SUCCESS: { label: 'Berhasil', variant: 'success' },
    FAILED: { label: 'Gagal', variant: 'destructive' },
    SKIPPED: { label: 'Dilewati', variant: 'outline' },
  }

export function rdmRowStatus(row: RdmPushStatusRowDto): {
  label: string
  variant: StatusVariant
} {
  if (row.lastPush) return STATUS[row.lastPush.status]
  if (row.accountVerified && row.hasSnapshot) {
    return { label: 'Siap dikirim', variant: 'info' }
  }
  return { label: 'Belum siap', variant: 'secondary' }
}

export function createRdmPushAllColumns(
  onView: (row: RdmPushStatusRowDto) => void,
): DataTableColumnDef<RdmPushStatusRowDto>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.index + 1),
    },
    {
      accessorKey: 'subjectName',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'teacherName',
      header: 'Guru Pengampu',
      meta: { align: 'left', mobileLabel: 'Guru Pengampu' },
      cell: ({ row }) => row.original.teacherName ?? '-',
    },
    {
      id: 'status',
      accessorFn: (row) => rdmRowStatus(row).label,
      header: 'Status',
      size: 128,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: RdmPushStatusRowDto) => rdmRowStatus(row).label,
      },
      cell: ({ row }) => {
        const status = rdmRowStatus(row.original)
        return h(Badge, { variant: status.variant }, () => status.label)
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      size: 72,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'icon-sm',
            'aria-label': 'Lihat Detail',
            onClick: (event: MouseEvent) => {
              event.stopPropagation()
              onView(row.original)
            },
          },
          () => h(Eye),
        ),
    },
  ]
}
