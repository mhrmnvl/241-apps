import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { SessionPerson } from '../services/gradingSheetService'

const SESSION_LABELS: Record<string, string> = {
  SUBMITTED: 'Terkumpul',
  GRADED: 'Dinilai',
  EXPIRED: 'Waktu habis',
}

const sessionScoreLabel = (person: SessionPerson): string => {
  if (person.rawScore == null && person.maxScore == null) return '-'
  const raw = person.rawScore == null ? '-' : formatNumber(person.rawScore)
  const max = person.maxScore == null ? '-' : formatNumber(person.maxScore)
  return `${raw} / ${max}`
}

export function buildRecapPeopleColumns(options: {
  onPreview: (person: SessionPerson) => void
  onPrint: (person: SessionPerson) => void
}): DataTableColumnDef<SessionPerson>[] {
  return [
    {
      id: 'number',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'No. Peserta',
        mobileValue: (row: SessionPerson) => row.participantNumber ?? '-',
      },
      cell: ({ row }) => row.original.participantNumber ?? '-',
    },
    {
      id: 'name',
      header: 'Nama Siswa',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: SessionPerson) => row.studentName ?? '-',
      },
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: SessionPerson) =>
          SESSION_LABELS[row.status] ?? row.status,
      },
      cell: ({ row }) =>
        SESSION_LABELS[row.original.status] ?? row.original.status,
    },
    {
      id: 'score',
      header: 'Nilai',
      meta: {
        align: 'center',
        mobileLabel: 'Nilai',
        mobileValue: (row: SessionPerson) => sessionScoreLabel(row),
      },
      cell: ({ row }) => sessionScoreLabel(row.original),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Pratinjau',
          hideEdit: true,
          hideDelete: true,
          items: [
            {
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint(row.original),
            },
          ],
          onManage: () => options.onPreview(row.original),
        }),
    },
  ]
}
