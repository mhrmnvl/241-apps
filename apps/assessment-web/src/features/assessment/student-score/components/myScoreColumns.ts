import { h } from 'vue'
import { Eye } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { assessmentTypeLabel } from '@/features/assessment/assessment-item/constants/category'
import type { StudentScoreItem } from '../types'

export interface MyScoreSubjectGroup {
  key: string
  subjectName: string
  teacherName: string
  classroomCode: string
  semesterId: string
  passingScore: number | null
  summative: StudentScoreItem[]
  asas: StudentScoreItem[]
}

export function groupMyScoresBySubject(
  rows: StudentScoreItem[],
): MyScoreSubjectGroup[] {
  const map = new Map<string, MyScoreSubjectGroup>()
  for (const row of rows) {
    const ta = row.assessmentItem?.teachingAssignment
    const subjectName = ta?.subject?.name?.trim() || 'Mata Pelajaran'
    const key = ta?.id ?? subjectName
    let group = map.get(key)
    if (!group) {
      group = {
        key,
        subjectName,
        teacherName: ta?.employee?.user?.profile?.name?.trim() || '-',
        classroomCode: ta?.classroom?.code?.trim() || '-',
        semesterId: ta?.semesterId ?? row.enrollment?.semesterId ?? '',
        passingScore: ta?.passingScore ?? null,
        summative: [],
        asas: [],
      }
      map.set(key, group)
    }
    if (row.assessmentItem?.type === 'FINAL') group.asas.push(row)
    else group.summative.push(row)
  }
  return Array.from(map.values()).sort((a, b) =>
    a.subjectName.localeCompare(b.subjectName, 'id', { numeric: true }),
  )
}

export function formatSummativeProgress(items: StudentScoreItem[]): string {
  return items.length === 0 ? '-' : `${items.length} nilai`
}

export function formatAsasScore(items: StudentScoreItem[]): string {
  const scored = items.find(
    (item) => item.score !== null && item.score !== undefined,
  )
  return scored ? String(scored.score) : '-'
}

function typeText(row: StudentScoreItem): string {
  const type = row.assessmentItem?.type
  return type ? assessmentTypeLabel(type) : '-'
}

function scoreText(row: StudentScoreItem): string {
  return row.score === null || row.score === undefined
    ? 'Belum dinilai'
    : String(row.score)
}

function renderScoreCell(row: StudentScoreItem) {
  return row.score === null || row.score === undefined
    ? h('span', { class: 'text-muted-foreground' }, 'Belum dinilai')
    : h('span', { class: 'tabular-nums' }, String(row.score))
}

export function createMyScoreSubjectColumns(
  onView: (group: MyScoreSubjectGroup) => void,
): DataTableColumnDef<MyScoreSubjectGroup>[] {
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
    },
    {
      id: 'summative',
      header: 'Sumatif',
      size: 112,
      meta: {
        align: 'center',
        mobileLabel: 'Sumatif',
        mobileValue: (row: MyScoreSubjectGroup) =>
          formatSummativeProgress(row.summative),
      },
      cell: ({ row }) => formatSummativeProgress(row.original.summative),
    },
    {
      id: 'asas',
      header: 'ASAS',
      size: 96,
      meta: {
        align: 'center',
        mobileLabel: 'ASAS',
        mobileValue: (row: MyScoreSubjectGroup) => formatAsasScore(row.asas),
      },
      cell: ({ row }) => formatAsasScore(row.original.asas),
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

const noColumn: DataTableColumnDef<StudentScoreItem> = {
  id: 'no',
  header: 'No',
  size: 48,
  enableSorting: false,
  meta: { align: 'center', mobile: 'hide', fixed: true },
  cell: ({ row }) => String(row.index + 1),
}

const nameColumn: DataTableColumnDef<StudentScoreItem> = {
  id: 'assessment',
  header: 'Penilaian',
  meta: {
    align: 'left',
    strong: true,
    mobile: 'title',
    mobileValue: (row: StudentScoreItem) => row.assessmentItem?.name ?? '-',
  },
  cell: ({ row }) => row.original.assessmentItem?.name ?? '-',
}

const scoreColumn: DataTableColumnDef<StudentScoreItem> = {
  accessorKey: 'score',
  header: 'Nilai',
  size: 120,
  meta: { align: 'center', mobileLabel: 'Nilai', mobileValue: scoreText },
  cell: ({ row }) => renderScoreCell(row.original),
}

const noteColumn: DataTableColumnDef<StudentScoreItem> = {
  id: 'note',
  header: 'Catatan',
  meta: {
    align: 'left',
    mobileLabel: 'Catatan',
    mobileValue: (row: StudentScoreItem) => row.note?.trim() || '-',
  },
  cell: ({ row }) => {
    const text = row.original.note?.trim()
    return h(
      'span',
      {
        class: text
          ? 'block min-w-56 whitespace-normal break-words normal-nums'
          : 'text-muted-foreground',
      },
      text || '-',
    )
  },
}

export const myScoreSummativeColumns: DataTableColumnDef<StudentScoreItem>[] = [
  noColumn,
  nameColumn,
  {
    id: 'type',
    header: 'Jenis',
    size: 120,
    meta: { align: 'center', mobileLabel: 'Jenis', mobileValue: typeText },
    cell: ({ row }) => typeText(row.original),
  },
  scoreColumn,
  noteColumn,
]

export const myScoreAsasColumns: DataTableColumnDef<StudentScoreItem>[] = [
  noColumn,
  nameColumn,
  scoreColumn,
  noteColumn,
]
