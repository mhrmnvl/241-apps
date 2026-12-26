import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import {
  ASSESSMENT_WEIGHT_TOTAL,
  DEFAULT_PART_WEIGHTS,
  WEIGHT_PARTS,
  WEIGHT_PART_LABELS,
  type PartWeights,
  type WeightPart,
} from '../types'

export interface SubjectWeightRow {
  id: string
  name: string
  gradeCount: number
  classroomCount: number
}

export interface GradeWeightRow {
  id: string
  name: string
  classroomCount: number
}

export interface AssessmentWeightRow {
  id: string
  classroomId: string
  subjectId: string
  classroomCode: string
  subjectName: string
  weights: PartWeights | null
}

function weightStatus(row: AssessmentWeightRow): {
  label: string
  variant: BadgeVariants['variant']
} {
  if (!row.weights) return { label: '-', variant: 'outline' }
  const total = WEIGHT_PARTS.reduce(
    (sum, part) => sum + (row.weights?.[part] ?? 0),
    0,
  )
  if (Math.round(total * 100) / 100 === ASSESSMENT_WEIGHT_TOTAL) {
    return { label: 'Lengkap', variant: 'success' }
  }
  if (total === 0) {
    return {
      label: `Belum Diatur (${DEFAULT_PART_WEIGHTS.SUMMATIVE}:${DEFAULT_PART_WEIGHTS.FINAL})`,
      variant: 'outline',
    }
  }
  return { label: 'Belum Lengkap', variant: 'warning' }
}

function formatWeight(row: AssessmentWeightRow, part: WeightPart): string {
  if (!row.weights) return '-'
  return `${row.weights[part] ?? 0}%`
}

export function createSubjectWeightColumns(
  onOpen: (row: SubjectWeightRow) => void,
): DataTableColumnDef<SubjectWeightRow>[] {
  return [
    {
      accessorKey: 'name',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobileLabel: 'Mata Pelajaran' },
      cell: ({ row }) => row.original.name,
    },
    {
      accessorKey: 'gradeCount',
      header: 'Tingkat',
      meta: { align: 'center', mobileLabel: 'Tingkat' },
      cell: ({ row }) => `${row.original.gradeCount} tingkat`,
    },
    {
      accessorKey: 'classroomCount',
      header: 'Kelas',
      meta: { align: 'center', mobileLabel: 'Kelas' },
      cell: ({ row }) => `${row.original.classroomCount} kelas`,
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onManage: () => onOpen(row.original),
        }),
    },
  ]
}

export function createGradeWeightColumns(
  onOpen: (row: GradeWeightRow) => void,
): DataTableColumnDef<GradeWeightRow>[] {
  return [
    {
      accessorKey: 'name',
      header: 'Tingkat',
      meta: {
        sortKind: 'grade',
        align: 'left',
        strong: true,
        mobileLabel: 'Tingkat',
      },
      cell: ({ row }) => row.original.name,
    },
    {
      accessorKey: 'classroomCount',
      header: 'Kelas',
      meta: { align: 'center', mobileLabel: 'Kelas' },
      cell: ({ row }) => `${row.original.classroomCount} kelas`,
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          manageLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onManage: () => onOpen(row.original),
        }),
    },
  ]
}

export function createClassroomWeightColumns(options: {
  canUpdate: boolean
  onEdit: (row: AssessmentWeightRow) => void
}): DataTableColumnDef<AssessmentWeightRow>[] {
  const partCols: DataTableColumnDef<AssessmentWeightRow>[] = WEIGHT_PARTS.map(
    (part) => ({
      id: part,
      header: WEIGHT_PART_LABELS[part],
      meta: {
        align: 'center',
        mobileLabel: WEIGHT_PART_LABELS[part],
        mobileValue: (row: AssessmentWeightRow) => formatWeight(row, part),
      },
      cell: ({ row }) => formatWeight(row.original, part),
    }),
  )

  return [
    {
      accessorKey: 'classroomCode',
      header: 'Kelas',
      meta: {
        sortKind: 'grade',
        align: 'center',
        mobileLabel: 'Kelas',
        mobileValue: (row: AssessmentWeightRow) => row.classroomCode,
      },
      cell: ({ row }) => row.original.classroomCode,
    },
    ...partCols,
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: AssessmentWeightRow) => weightStatus(row).label,
      },
      cell: ({ row }) => {
        const { label, variant } = weightStatus(row.original)
        return h(Badge, { variant }, () => label)
      },
    },
    ...(options.canUpdate
      ? [
          {
            id: 'actions',
            header: 'Aksi',
            enableSorting: false,
            meta: { align: 'center' as const },
            cell: ({ row }: { row: { original: AssessmentWeightRow } }) =>
              h(ActionCell, {
                editLabel: 'Atur',
                hideDelete: true,
                onEdit: () => options.onEdit(row.original),
              }),
          },
        ]
      : []),
  ]
}
