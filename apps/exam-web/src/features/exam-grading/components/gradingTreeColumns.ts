import {
  formatDate,
  formatTime,
} from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { KeyRound } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { GradingSchedule } from '../types'
import type {
  GradeNode,
  SubjectNode,
} from '../composables/useGradingScheduleTree'
import { progressRank, withSortValues } from '../utils/sortRows'
import { buildGradingScheduleColumns } from './gradingColumns'
import {
  buildPeriodColumns,
  progressOfRows,
  sumOf,
  withProgress,
} from './gradingPeriodColumns'

export { buildPeriodColumns }

function sumCol<T extends { classes: GradingSchedule[] }>(
  id: string,
  header: string,
  field: 'sessions' | 'awaitingGrading',
): DataTableColumnDef<T> {
  return {
    id,
    header,
    meta: {
      align: 'center',
      mobileValue: (row: T) => sumOf(row.classes, field),
    },
    cell: ({ row }) => String(sumOf(row.original.classes, field)),
  }
}

export function buildSubjectColumns(
  onOpen: (row: SubjectNode) => void,
): DataTableColumnDef<SubjectNode>[] {
  const cols: DataTableColumnDef<SubjectNode>[] = [
    {
      id: 'subject',
      header: 'Mata Pelajaran',
      meta: { mobile: 'title', mobileValue: (row: SubjectNode) => row.subject },
      cell: ({ row }) => row.original.subject,
    },
    {
      id: 'date',
      header: 'Tanggal',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectNode) => formatDate(row.startsAt),
        sortValue: (row: SubjectNode) => row.startsAt,
      },
      cell: ({ row }) => formatDate(row.original.startsAt),
    },
    {
      id: 'time',
      header: 'Waktu',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectNode) =>
          `${formatTime(row.startsAt)} - ${formatTime(row.endsAt)}`,
      },
      cell: ({ row }) =>
        `${formatTime(row.original.startsAt)} - ${formatTime(row.original.endsAt)}`,
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: SubjectNode) => row.classes.length,
      },
      cell: ({ row }) => String(row.original.classes.length),
    },
    sumCol<SubjectNode>('sessions', 'Jumlah Siswa', 'sessions'),
    sumCol<SubjectNode>('awaiting', 'Perlu Dinilai', 'awaitingGrading'),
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
          onView: () => onOpen(row.original),
        }),
    },
  ]
  return withSortValues(
    withProgress(cols, (row) => progressOfRows(row.classes)),
    {
      subject: (row) => row.subject,
      date: (row) => row.startsAt.slice(0, 10),
      time: (row) => row.startsAt,
      classes: (row) => row.classes.length,
      sessions: (row) => sumOf(row.classes, 'sessions'),
      awaiting: (row) => sumOf(row.classes, 'awaitingGrading'),
      progress: (row) => progressRank(progressOfRows(row.classes)),
    },
  )
}

function singlePackageId(classes: GradingSchedule[]): string | null {
  const ids = new Set(
    classes.map((entry) => entry.packageId).filter((id): id is string => !!id),
  )
  return ids.size === 1 ? ([...ids][0] ?? null) : null
}

export function buildGradeColumns(
  onOpen: (row: GradeNode) => void,
  options?: {
    canAdjustKey?: boolean
    onAdjustKey?: (row: GradeNode, packageId: string) => void
  },
): DataTableColumnDef<GradeNode>[] {
  const cols: DataTableColumnDef<GradeNode>[] = [
    {
      id: 'grade',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        mobile: 'title',
        mobileValue: (row: GradeNode) => row.grade,
      },
      cell: ({ row }) => row.original.grade,
    },
    {
      id: 'classes',
      header: 'Jumlah Kelas',
      meta: {
        align: 'center',
        mobileValue: (row: GradeNode) => row.classes.length,
      },
      cell: ({ row }) => String(row.original.classes.length),
    },
    sumCol<GradeNode>('sessions', 'Jumlah Siswa', 'sessions'),
    sumCol<GradeNode>('awaiting', 'Perlu Dinilai', 'awaitingGrading'),
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const packageId = options?.canAdjustKey
          ? singlePackageId(row.original.classes)
          : null
        return h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          items: packageId
            ? [
                {
                  label: 'Ralat kunci',
                  icon: KeyRound,
                  onClick: () =>
                    options?.onAdjustKey?.(row.original, packageId),
                },
              ]
            : [],
          onView: () => onOpen(row.original),
        })
      },
    },
  ]
  return withSortValues(
    withProgress(cols, (row) => progressOfRows(row.classes)),
    {
      grade: (row) => row.id,
      classes: (row) => row.classes.length,
      sessions: (row) => sumOf(row.classes, 'sessions'),
      awaiting: (row) => sumOf(row.classes, 'awaitingGrading'),
      progress: (row) => progressRank(progressOfRows(row.classes)),
    },
  )
}

export function buildClassColumns(options: {
  subjectName: (schedule: GradingSchedule) => string
  canParticipants: boolean
  onParticipants: (schedule: GradingSchedule) => void
  canAdjustKey?: boolean
  onAdjustKey?: (schedule: GradingSchedule) => void
  onOpen: (schedule: GradingSchedule) => void
}): DataTableColumnDef<GradingSchedule>[] {
  return withSortValues(
    withProgress(buildGradingScheduleColumns(options), (row) =>
      progressOfRows([row]),
    ),
    {
      type: (row) => row.type,
      title: (row) => options.subjectName(row),
      grade: (row) => row.classroomName ?? '',
      classroom: (row) => row.classroomName ?? '',
      date: (row) => row.startsAt.slice(0, 10),
      start: (row) => row.startsAt,
      end: (row) => row.endsAt,
      sessions: (row) => row.sessions,
      awaiting: (row) => row.awaitingGrading,
      graded: (row) => row.graded,
      progress: (row) => progressRank(progressOfRows([row])),
    },
  )
}
