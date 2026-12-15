import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { RaporPrintPart } from '../../rapor-format/types'
import type { PrintStudentRow } from '../composables/usePrintRapor'

export const CLASS_PRINT_ITEMS: { part: RaporPrintPart; label: string }[] = [
  { part: 'sampul', label: 'Sampul' },
  { part: 'identitas', label: 'Identitas' },
  { part: 'nilai', label: 'Nilai' },
  { part: 'rapor', label: 'Rapor' },
  { part: 'rekap', label: 'Rekap' },
]

const birthText = (student: PrintStudentRow): string => {
  if (!student.birthPlace && !student.birthDate) return '-'
  const date = student.birthDate
    ? new Date(student.birthDate).toLocaleDateString('id-ID', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
      })
    : ''
  return [student.birthPlace, date].filter(Boolean).join(', ')
}

export function buildPrintRaporColumns(
  onPrintStudent: (enrollmentId: string, part: RaporPrintPart) => void,
): DataTableColumnDef<PrintStudentRow>[] {
  return [
    { id: 'no', header: 'No', cell: ({ row }) => row.original.no },
    {
      id: 'name',
      header: 'Nama Lengkap',
      meta: { align: 'left', strong: true, mobile: 'title', sortable: true },
      accessorFn: (row) => row.studentName ?? '',
      cell: ({ row }) => row.original.studentName ?? '-',
    },
    {
      id: 'nis',
      header: 'NIS',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => row.studentNis ?? '',
      cell: ({ row }) => row.original.studentNis ?? '-',
    },
    {
      id: 'nisn',
      header: 'NISN',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => row.studentNisn ?? '',
      cell: ({ row }) => row.original.studentNisn ?? '-',
    },
    {
      id: 'gender',
      header: 'L/P',
      meta: { align: 'center', sortable: true },
      accessorFn: (row) => row.gender ?? '',
      cell: ({ row }) =>
        row.original.gender === 'MALE'
          ? 'L'
          : row.original.gender === 'FEMALE'
            ? 'P'
            : '-',
    },
    {
      id: 'birth',
      header: 'Tempat, Tanggal Lahir',
      meta: { align: 'left' },
      accessorFn: (row) => row.birthDate ?? '',
      cell: ({ row }) => birthText(row.original),
    },
    {
      id: 'actions',
      header: 'Opsi',
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: CLASS_PRINT_ITEMS.map((item) => ({
            label: `Cetak ${item.label.toLowerCase()}`,
            icon: Printer,
            onClick: () =>
              onPrintStudent(row.original.enrollmentId, item.part),
          })),
        }),
    },
  ]
}
