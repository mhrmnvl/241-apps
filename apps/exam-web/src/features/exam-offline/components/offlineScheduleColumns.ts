import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  formatDay,
  formatTime,
} from '@/features/exam-schedule/utils/formatWindow'
import { offlineKindLabel, type OfflineSchedule } from '../types'

type Count = 'scored' | 'absent' | 'missing' | 'published'

const COUNT_HEADERS: Record<Count, string> = {
  scored: 'Dinilai',
  absent: 'Tidak hadir',
  missing: 'Belum dinilai',
  published: 'Terkirim',
}

const subjectText = (row: OfflineSchedule) => row.subjectName ?? '-'
const classroomText = (row: OfflineSchedule) => row.classroomName ?? '-'
const kindText = (row: OfflineSchedule) => offlineKindLabel(row.offlineKind)

const textColumn = (
  id: string,
  header: string,
  read: (row: OfflineSchedule) => string,
): DataTableColumnDef<OfflineSchedule> => ({
  id,
  header,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

export function buildOfflineScheduleColumns(options: {
  onOpen: (schedule: OfflineSchedule) => void
}): DataTableColumnDef<OfflineSchedule>[] {
  return [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => subjectText(row.original),
    },
    textColumn('classroom', 'Kelas', classroomText),
    textColumn('kind', 'Jenis', kindText),
    textColumn('date', 'Tanggal', (row) => formatDay(row.startsAt)),
    textColumn('start', 'Mulai', (row) => formatTime(row.startsAt)),
    textColumn('end', 'Selesai', (row) => formatTime(row.endsAt)),
    textColumn('maxScore', 'Maksimum', (row) => String(row.maxScore)),
    ...(Object.keys(COUNT_HEADERS) as Count[]).map((key) =>
      textColumn(key, COUNT_HEADERS[key], (row) => String(row[key])),
    ),
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpen(row.original),
        }),
    },
  ]
}
