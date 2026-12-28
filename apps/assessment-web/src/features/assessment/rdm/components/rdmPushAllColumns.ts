import { h } from 'vue'
import { Eye } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { RdmPushStatusRowDto } from '../types'

type StatusVariant =
  'success' | 'destructive' | 'outline' | 'info' | 'secondary'

export const RDM_ROW_STATUS_BADGES: Record<
  RdmPushStatusRowDto['status'],
  { label: string; variant: StatusVariant }
> = {
  SUCCESS: { label: 'Berhasil', variant: 'success' },
  FAILED: { label: 'Gagal', variant: 'destructive' },
  SKIPPED: { label: 'Dilewati', variant: 'outline' },
  READY: { label: 'Siap dikirim', variant: 'info' },
  NOT_READY: { label: 'Belum siap', variant: 'secondary' },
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
      accessorFn: (row) => RDM_ROW_STATUS_BADGES[row.status].label,
      header: 'Status',
      size: 128,
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: RdmPushStatusRowDto) =>
          RDM_ROW_STATUS_BADGES[row.status].label,
      },
      cell: ({ row }) => {
        const status = RDM_ROW_STATUS_BADGES[row.original.status]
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
            variant: 'outline',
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
