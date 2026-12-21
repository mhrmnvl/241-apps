import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'

export interface TeachingDirectoryRow {
  id: string
  no: number
  subjectName: string
  teacher: string
}

export function createTeachingDirectoryColumns(
  onOpen: (id: string) => void,
): DataTableColumnDef<TeachingDirectoryRow>[] {
  return [
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => String(row.original.no),
    },
    {
      id: 'subjectName',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.subjectName,
    },
    {
      id: 'teacher',
      header: 'Guru Pengampu',
      meta: { align: 'left', mobileLabel: 'Guru Pengampu' },
      cell: ({ row }) => row.original.teacher,
    },
    {
      id: 'actions',
      header: 'Aksi',
      size: 72,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: 'Buka',
          hideEdit: true,
          hideDelete: true,
          onView: () => onOpen(row.original.id),
        }),
    },
  ]
}
