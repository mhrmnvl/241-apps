import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { LeggerRow, LeggerSubjectDto } from '../types'

const decimal = (value: number | null | undefined) =>
  value === null || value === undefined
    ? '-'
    : new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(value)

const numberCol = (
  id: string,
  header: string,
  read: (row: LeggerRow) => string | number,
): DataTableColumnDef<LeggerRow> => ({
  id,
  header,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

export function buildLeggerColumns(
  subjects: LeggerSubjectDto[],
): DataTableColumnDef<LeggerRow>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      meta: { align: 'center', mobile: 'hide' },
      cell: ({ row }) => row.original.no,
    },
    {
      id: 'name',
      header: 'Nama',
      size: 220,
      meta: { align: 'left', strong: true, mobile: 'title' },
      accessorFn: (row) => row.studentName ?? '',
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    ...subjects.map((subject) =>
      numberCol(`subject-${subject.subjectId}`, subject.name, (row) =>
        decimal(row.scores[subject.subjectId]),
      ),
    ),
    numberCol('total', 'Jumlah', (row) => decimal(row.total)),
    numberCol('average', 'Rata-rata', (row) => decimal(row.average)),
    numberCol('rank', 'Peringkat', (row) => row.rank ?? '-'),
    numberCol('sick', 'S', (row) => row.absence.sickDays),
    numberCol('excused', 'I', (row) => row.absence.excusedDays),
    numberCol('absent', 'A', (row) => row.absence.absentDays),
  ]
}
