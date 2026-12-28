import type { TableColumn } from '@mts241alikhlash/ui'
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { h } from 'vue'
import type { WaveSummaryDto } from '../types'

interface WaveColumnCallbacks {
  canUpdate: boolean
  canDelete: boolean
  onEdit: (wave: WaveSummaryDto) => void
  onDelete: (wave: WaveSummaryDto) => Promise<void>
}

function quotaLabel(wave: WaveSummaryDto): string {
  const label = `${wave.filledCount} / ${wave.quota}`
  return wave.filledCount >= wave.quota ? `${label} · Penuh` : label
}

export function buildWaveColumns(
  callbacks: WaveColumnCallbacks,
): TableColumn<WaveSummaryDto>[] {
  return [
    {
      id: 'no',
      header: 'No',
      enableSorting: false,
      cell: ({ row }) => row.index + 1,
    },
    {
      accessorKey: 'code',
      header: 'Kode',
      meta: { align: 'center', mobile: 'hide' },
    },
    {
      accessorKey: 'name',
      header: 'Nama',
      meta: { align: 'left', strong: true },
    },
    {
      id: 'academicYear',
      header: 'Tahun Ajaran',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.academicYear?.name ?? '-',
    },
    {
      id: 'period',
      header: 'Periode',
      meta: { align: 'center' },
      cell: ({ row }) =>
        `${formatDate(row.original.startDate)} – ${formatDate(row.original.endDate)}`,
    },
    {
      id: 'quota',
      header: 'Kuota',
      meta: { align: 'center' },
      cell: ({ row }) => quotaLabel(row.original),
    },
    {
      id: 'fee',
      header: 'Biaya',
      meta: { align: 'center' },
      cell: ({ row }) => formatRupiah(row.original.registrationFee),
    },
    {
      id: 'isActive',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row) => (row.isActive ? 'Aktif' : 'Nonaktif'),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isActive ? 'default' : 'secondary' },
          () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
        ),
    },
    ...(callbacks.canUpdate || callbacks.canDelete
      ? [
          {
            id: 'actions',
            header: 'Aksi',
            enableSorting: false,
            cell: ({ row }: { row: { original: WaveSummaryDto } }) =>
              h(ActionCell, {
                hideEdit: !callbacks.canUpdate,
                hideDelete: !callbacks.canDelete,
                onEdit: () => callbacks.onEdit(row.original),
                deleteTitle: 'Hapus gelombang?',
                deleteDescription: `Gelombang "${row.original.name}" akan dihapus permanen.`,
                onDelete: confirmedDelete(() =>
                  callbacks.onDelete(row.original),
                ),
              }),
          },
        ]
      : []),
  ]
}
