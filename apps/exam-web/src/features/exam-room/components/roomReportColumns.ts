import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Download, RefreshCw } from '@lucide/vue'
import { reportStatusLabel, type RoomReportSummary } from '../types'
import {
  buildDayColumns,
  buildSubjectColumns,
  reportActionCell,
  type NodeActions,
} from './roomReportGroupColumns'

export { buildDayColumns, buildSubjectColumns }

const FILE_UPLOADED = 'Berkas terunggah'

const statusVariant = (status: string) =>
  status === 'VERIFIED'
    ? 'default'
    : status === 'SUBMITTED'
      ? 'secondary'
      : 'outline'

export function buildRoomReportColumns(
  options: NodeActions<RoomReportSummary>,
): DataTableColumnDef<RoomReportSummary>[] {
  return [
    {
      id: 'room',
      header: 'Ruangan',
      meta: {
        align: 'center',
        mobileLabel: 'Ruangan',
        mobileValue: (row: RoomReportSummary) => row.roomName,
      },
      cell: ({ row }) => row.original.roomName,
    },
    {
      id: 'registered',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Peserta',
        mobileValue: (row: RoomReportSummary) => String(row.registeredCount),
      },
      cell: ({ row }) => h('span', String(row.original.registeredCount)),
    },
    {
      id: 'supervisor',
      header: 'Pengawas',
      meta: {
        align: 'center',
        mobileLabel: 'Pengawas',
        mobileValue: (row: RoomReportSummary) =>
          row.supervisorName ?? 'Belum ditentukan',
      },
      cell: ({ row }) => row.original.supervisorName ?? 'Belum ditentukan',
    },
    {
      id: 'file',
      header: 'Berkas',
      meta: {
        align: 'center',
        mobileLabel: 'Berkas',
        mobileValue: (row: RoomReportSummary) =>
          row.hasAttachment ? FILE_UPLOADED : '-',
      },
      cell: ({ row }) =>
        row.original.hasAttachment
          ? h(Badge, { variant: 'secondary' }, () => FILE_UPLOADED)
          : '-',
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: RoomReportSummary) => reportStatusLabel(row.status),
      },
      cell: ({ row }) =>
        h(Badge, { variant: statusVariant(row.original.status) }, () =>
          reportStatusLabel(row.original.status),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        reportActionCell(
          row.original,
          options,
          row.original.status === 'DRAFT',
          [
            ...(options.onDownload && row.original.hasAttachment
              ? [
                  {
                    label: 'Unduh berkas',
                    icon: Download,
                    onClick: () => options.onDownload?.(row.original),
                  },
                ]
              : []),
            ...(options.onReplace &&
            options.canReplace &&
            row.original.status === 'SUBMITTED'
              ? [
                  {
                    label: 'Ganti berkas',
                    icon: RefreshCw,
                    onClick: () => options.onReplace?.(row.original),
                  },
                ]
              : []),
          ],
        ),
    },
  ]
}
