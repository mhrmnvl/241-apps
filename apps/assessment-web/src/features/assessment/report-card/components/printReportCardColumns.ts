import { genderInitial } from '@mts241alikhlash/web-shared/constants/labels'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { ReportCardPrintPart } from '../../report-card-format/types'
import type { PrintStudentRow } from '../composables/usePrintReportCard'

export const CLASS_PRINT_ITEMS: { part: ReportCardPrintPart; label: string }[] =
  [
    { part: 'cover', label: 'Sampul' },
    { part: 'identity', label: 'Identitas' },
    { part: 'scores', label: 'Nilai' },
    { part: 'report', label: 'Rapor' },
    { part: 'recap', label: 'Rekap' },
  ]

const birthText = (student: PrintStudentRow): string => {
  if (!student.birthPlace && !student.birthDate) return '-'
  const date = student.birthDate ? formatDate(student.birthDate) : ''
  return [student.birthPlace, date].filter(Boolean).join(', ')
}

export function buildPrintReportCardColumns(
  onPrintStudent: (enrollmentId: string, part: ReportCardPrintPart) => void,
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
      cell: ({ row }) => genderInitial(row.original.gender),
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
      header: 'Aksi',
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          items: CLASS_PRINT_ITEMS.map((item) => ({
            label: `Cetak ${item.label.toLowerCase()}`,
            icon: Printer,
            onClick: () => onPrintStudent(row.original.enrollmentId, item.part),
          })),
        }),
    },
  ]
}
