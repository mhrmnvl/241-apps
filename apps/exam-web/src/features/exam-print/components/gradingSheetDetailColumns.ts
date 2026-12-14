import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import type { SessionPerson } from '../services/gradingSheetService'

const SESSION_LABELS: Record<string, string> = {
  SUBMITTED: 'Terkumpul',
  GRADED: 'Dinilai',
  EXPIRED: 'Waktu habis',
}

const printItem = (onClick: () => void) => ({
  label: 'Cetak',
  icon: Printer,
  onClick,
})

export function buildGradingClassColumns(options: {
  onOpen: (schedule: GradingSchedule) => void
  onPrint: (schedule: GradingSchedule) => void
}): DataTableColumnDef<GradingSchedule>[] {
  return [
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: GradingSchedule) =>
          gradeText(gradeOfClassroom(row.classroomName ?? null)),
      },
      cell: ({ row }) =>
        gradeText(gradeOfClassroom(row.original.classroomName ?? null)),
    },
    {
      id: 'classroom',
      header: 'Kelas',
      meta: {
        sortKind: 'grade',
        mobile: 'title',
        mobileValue: (row: GradingSchedule) => row.classroomName ?? '-',
      },
      cell: ({ row }) => row.original.classroomName ?? '-',
    },
    {
      id: 'sessions',
      header: 'Jumlah Siswa',
      meta: {
        align: 'center',
        mobileValue: (row: GradingSchedule) => row.sessions,
      },
      cell: ({ row }) => String(row.original.sessions),
    },
    {
      id: 'awaiting',
      header: 'Perlu Diperiksa',
      meta: {
        align: 'center',
        mobileValue: (row: GradingSchedule) => row.awaitingGrading,
      },
      cell: ({ row }) => String(row.original.awaitingGrading),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Lihat',
          hideEdit: true,
          hideDelete: true,
          items: [printItem(() => options.onPrint(row.original))],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}

export function buildGradingPersonColumns(options: {
  onPreview: (person: SessionPerson) => void
  onPrint: (person: SessionPerson) => void
}): DataTableColumnDef<SessionPerson>[] {
  return [
    {
      id: 'number',
      header: 'Nomor Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'Nomor Peserta',
        mobileValue: (row: SessionPerson) => row.participantNumber ?? '-',
      },
      cell: ({ row }) => row.original.participantNumber ?? '-',
    },
    {
      id: 'name',
      header: 'Nama Peserta',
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
        mobileValue: (row: SessionPerson) => SESSION_LABELS[row.status] ?? '-',
      },
      cell: ({ row }) => SESSION_LABELS[row.original.status] ?? '-',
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
          items: [printItem(() => options.onPrint(row.original))],
          onManage: () => options.onPreview(row.original),
        }),
    },
  ]
}
