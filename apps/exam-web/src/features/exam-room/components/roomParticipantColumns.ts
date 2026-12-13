import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import {
  classOfClassroom,
  gradeOfClassroom,
} from '@/features/exam-shared/classroomName'
import type { RoomMonitorParticipant } from '../types'
import {
  renderParticipantActionsCell,
  type RoomParticipantColumnOptions,
} from './roomParticipantActions'
import {
  clientLabel,
  isLowBattery,
  progressText,
  readinessWarnings,
  syncText,
} from './roomParticipantHelpers'
import { buildParticipantTelemetryColumns } from './roomParticipantTelemetryColumns'

export {
  clientLabel,
  isLowBattery,
  readinessWarnings,
  syncText,
  type RoomParticipantColumnOptions,
}

export function buildRoomParticipantColumns(
  options: RoomParticipantColumnOptions,
): DataTableColumnDef<RoomMonitorParticipant>[] {
  return [
    {
      id: 'seat',
      header: 'Kursi',
      meta: {
        align: 'center',
        mobileLabel: 'Kursi',
        mobileValue: (row: RoomMonitorParticipant) =>
          String(row.seatNumber).padStart(2, '0'),
      },
      cell: ({ row }) =>
        h('span', String(row.original.seatNumber).padStart(2, '0')),
    },
    {
      id: 'participantNumber',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'No. Peserta',
        mobileValue: (row: RoomMonitorParticipant) =>
          row.participantNumber ?? '-',
      },
      cell: ({ row }) => h('span', row.original.participantNumber ?? '-'),
    },
    {
      id: 'participant',
      header: 'Nama',
      meta: {
        align: 'left',
        strong: true,
        mobileLabel: 'Nama',
        mobileValue: (row: RoomMonitorParticipant) =>
          row.studentName ?? 'Siswa tidak ditemukan',
      },
      cell: ({ row }) =>
        h('span', row.original.studentName ?? 'Siswa tidak ditemukan'),
    },
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        mobile: 'hide',
        align: 'center',
        mobileLabel: 'Tingkat',
        mobileValue: (row: RoomMonitorParticipant) =>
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
        mobile: 'hide',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: (row: RoomMonitorParticipant) =>
          classOfClassroom(row.classroomName ?? null),
      },
      cell: ({ row }) => classOfClassroom(row.original.classroomName ?? null),
    },
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: {
        mobile: 'hide',
        align: 'left',
        mobileLabel: 'Mata Pelajaran',
        mobileValue: (row: RoomMonitorParticipant) => row.subjectName ?? '-',
      },
      cell: ({ row }) => row.original.subjectName ?? '-',
    },
    {
      id: 'progress',
      header: 'Progres',
      meta: {
        align: 'center',
        mobileLabel: 'Progres',
        mobileValue: progressText,
      },
      cell: ({ row }) =>
        h('span', { class: 'whitespace-nowrap' }, progressText(row.original)),
    },
    ...buildParticipantTelemetryColumns(),
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) => renderParticipantActionsCell(row.original, options),
    },
  ]
}
