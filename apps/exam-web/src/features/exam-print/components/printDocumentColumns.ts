import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import {
  compareClassroom,
  compareGrade,
} from '@/features/exam-shared/classroomName'
import type { PrintScopeOption } from '../composables/usePrintScope'
import { ALL_SCOPES } from '../composables/usePrintScope'
import { gradeOf } from '../format'
import type { PrintPackRoom } from '../types'

export const CAKUPAN = {
  all: 'Semua dokumen',
  room: 'Per ruangan',
  class: 'Per kelas',
  grade: 'Per tingkat',
} as const

export type Cakupan = keyof typeof CAKUPAN

export function buildPrintScopes(rooms: PrintPackRoom[]): PrintScopeOption[] {
  const classes = [
    ...new Set(
      rooms.flatMap((room) =>
        room.students
          .map((student) => student.classroomName)
          .filter((name): name is string => name !== null),
      ),
    ),
  ].sort(compareClassroom)
  const grades = [
    ...new Set(
      classes.map((name) => gradeOf(name)).filter((grade) => grade !== null),
    ),
  ].sort(compareGrade)
  return [
    ...rooms.map((room) => ({
      key: `room:${room.id}`,
      label: `${room.code} · ${room.name}`,
      group: 'room' as const,
    })),
    ...classes.map((name) => ({
      key: `class:${name}`,
      label: name,
      group: 'class' as const,
    })),
    ...grades.map((grade) => ({
      key: `grade:${grade}`,
      label: `Tingkat ${gradeText(String(grade))}`,
      group: 'grade' as const,
    })),
  ]
}

export function filterPrintedRooms(
  sourceRooms: PrintPackRoom[],
  scope: string,
  activeRoom: PrintPackRoom | null,
): PrintPackRoom[] {
  if (scope === ALL_SCOPES) {
    return activeRoom ? [activeRoom] : sourceRooms
  }
  if (scope.startsWith('room:')) {
    const id = scope.slice('room:'.length)
    return sourceRooms.filter((room) => room.id === id)
  }
  if (scope.startsWith('one:')) {
    const studentId = scope.slice('one:'.length)
    return sourceRooms
      .map((room) => ({
        ...room,
        students: room.students.filter(
          (student) => student.studentId === studentId,
        ),
      }))
      .filter((room) => room.students.length > 0)
  }
  const isGrade = scope.startsWith('grade:')
  const value = scope.slice(isGrade ? 'grade:'.length : 'class:'.length)
  return sourceRooms
    .map((room) => ({
      ...room,
      students: room.students.filter((student) =>
        isGrade
          ? gradeOf(student.classroomName ?? null) === value
          : student.classroomName === value,
      ),
    }))
    .filter((room) => room.students.length > 0)
}

export function buildPrintRoomColumns(options: {
  onOpen: (room: PrintPackRoom) => void
  onPrint: (room: PrintPackRoom) => void
}): DataTableColumnDef<PrintPackRoom>[] {
  return [
    {
      id: 'code',
      header: 'Kode',
      meta: {
        align: 'center',
        mobileLabel: 'Kode',
        mobileValue: (row: PrintPackRoom) => row.code,
      },
      cell: ({ row }) => row.original.code,
    },
    {
      id: 'name',
      header: 'Ruangan',
      meta: {
        strong: true,
        mobile: 'title',
        mobileValue: (row: PrintPackRoom) => row.name,
      },
      cell: ({ row }) => row.original.name,
    },
    {
      id: 'building',
      header: 'Gedung',
      meta: {
        align: 'center',
        mobileLabel: 'Gedung',
        mobileValue: (row: PrintPackRoom) => row.building ?? '-',
      },
      cell: ({ row }) => row.original.building ?? '-',
    },
    {
      id: 'students',
      header: 'Jumlah Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Peserta',
        mobileValue: (row: PrintPackRoom) => row.students.length,
      },
      cell: ({ row }) => String(row.original.students.length),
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
          items: [
            {
              label: 'Cetak',
              icon: Printer,
              onClick: () => options.onPrint(row.original),
            },
          ],
          onManage: () => options.onOpen(row.original),
        }),
    },
  ]
}
