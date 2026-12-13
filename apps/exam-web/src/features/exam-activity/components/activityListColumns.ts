import { h } from 'vue'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { examTypeLabel } from '@/features/exam-shared/examType'
import {
  activityStatusLabel,
  OFFLINE_KIND_LABELS,
  type ActivityStatus,
  type ExamActivityRecord,
} from '../types'
import {
  renderActivityActionCell,
  type ActivityColumnOptions,
} from './activityActionCell'
import DeliveryBadge from './DeliveryBadge.vue'

export type { ActivityColumnOptions }

const STATUS_VARIANT = {
  DRAFT: 'outline',
  SCHEDULED: 'info',
  ACTIVE: 'success',
  CLOSED: 'secondary',
} as const satisfies Record<ActivityStatus, string>

const dateOnly = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
})
const timeOnly = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
})
const dateOf = (iso: string): string => dateOnly.format(new Date(iso))
const timeOf = (iso: string): string => timeOnly.format(new Date(iso))

export function buildActivityColumns(
  options: ActivityColumnOptions,
): DataTableColumnDef<ExamActivityRecord>[] {
  return [
    {
      id: 'type',
      header: 'Jenis',
      meta: {
        align: 'center',
        mobileLabel: 'Jenis',
        mobileValue: (row: ExamActivityRecord) =>
          row.type ? examTypeLabel(row.type) : '-',
      },
      cell: ({ row }) =>
        row.original.type ? examTypeLabel(row.original.type) : '-',
    },
    {
      id: 'delivery',
      header: 'Mode',
      meta: {
        align: 'center',
        mobileLabel: 'Mode',
        mobileValue: (row: ExamActivityRecord) =>
          row.deliveryMode === 'OFFLINE'
            ? `Offline${row.offlineKind ? ` · ${OFFLINE_KIND_LABELS[row.offlineKind]}` : ''}`
            : 'Online',
      },
      cell: ({ row }) =>
        h(DeliveryBadge, {
          deliveryMode: row.original.deliveryMode,
          offlineKind: row.original.offlineKind ?? null,
        }),
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        mobile: 'title',
        mobileValue: (row: ExamActivityRecord) => row.subjectName ?? 'Kegiatan',
      },
      cell: ({ row }) => row.original.subjectName ?? 'Kegiatan',
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: ExamActivityRecord) => gradeText(row.gradeName),
      },
      cell: ({ row }) => gradeText(row.original.gradeName),
    },
    {
      id: 'startDate',
      header: 'Tanggal Mulai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Mulai',
        mobileValue: (row: ExamActivityRecord) => dateOf(row.startsAt),
        sortValue: (row: ExamActivityRecord) => row.startsAt,
      },
      cell: ({ row }) => dateOf(row.original.startsAt),
    },
    {
      id: 'endDate',
      header: 'Tanggal Selesai',
      meta: {
        align: 'center',
        mobileLabel: 'Tanggal Selesai',
        mobileValue: (row: ExamActivityRecord) => dateOf(row.endsAt),
        sortValue: (row: ExamActivityRecord) => row.endsAt,
      },
      cell: ({ row }) => dateOf(row.original.endsAt),
    },
    {
      id: 'time',
      header: 'Jam',
      meta: {
        align: 'center',
        mobileLabel: 'Jam',
        mobileValue: (row: ExamActivityRecord) =>
          `${timeOf(row.startsAt)} - ${timeOf(row.endsAt)}`,
      },
      cell: ({ row }) =>
        `${timeOf(row.original.startsAt)} - ${timeOf(row.original.endsAt)}`,
    },
    {
      id: 'duration',
      header: 'Durasi',
      meta: {
        align: 'center',
        mobileLabel: 'Durasi',
        mobileValue: (row: ExamActivityRecord) =>
          `${row.durationMinutes} menit`,
      },
      cell: ({ row }) => `${row.original.durationMinutes} menit`,
    },
    {
      id: 'token',
      header: 'Token',
      meta: {
        align: 'center',
        mobileLabel: 'Token',
        mobileValue: (row: ExamActivityRecord) =>
          row.tokenMode === 'ROTATING' ? 'Berputar' : 'Tetap',
      },
      cell: ({ row }) =>
        row.original.tokenMode === 'ROTATING' ? 'Berputar' : 'Tetap',
    },
    {
      id: 'package',
      header: 'Paket',
      meta: {
        align: 'center',
        mobileLabel: 'Paket',
        mobileValue: (row: ExamActivityRecord) =>
          row.deliveryMode === 'OFFLINE'
            ? '-'
            : row.packageId === null
              ? 'Menunggu paket'
              : 'Terpasang',
      },
      cell: ({ row }) =>
        row.original.deliveryMode === 'OFFLINE'
          ? '-'
          : row.original.packageId === null
            ? h(Badge, { variant: 'warning' }, () => 'Menunggu paket')
            : h(Badge, { variant: 'success' }, () => 'Terpasang'),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: ExamActivityRecord) =>
          activityStatusLabel(row.status),
      },
      cell: ({ row }) =>
        h(Badge, { variant: STATUS_VARIANT[row.original.status] }, () =>
          activityStatusLabel(row.original.status),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => renderActivityActionCell(row.original, options),
    },
  ]
}
