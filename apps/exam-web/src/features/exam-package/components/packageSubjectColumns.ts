import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import type { NamedOption } from '@/features/exam-bank/types'
import type { ExamPackageSummary } from '../types'

export interface PackageSubjectRow {
  id: string
  name: string
  total: number
}

export function groupPackagesBySubject(
  subjects: NamedOption[],
  packages: ExamPackageSummary[],
  subjectNameOf: (id: string) => string,
): PackageSubjectRow[] {
  const map = new Map<string, PackageSubjectRow>()
  for (const subject of subjects) {
    map.set(subject.id, {
      id: subject.id,
      name: subject.name,
      total: 0,
    })
  }
  for (const pkg of packages) {
    let row = map.get(pkg.subjectId)
    if (!row) {
      row = {
        id: pkg.subjectId,
        name: subjectNameOf(pkg.subjectId),
        total: 0,
      }
      map.set(pkg.subjectId, row)
    }
    row.total += 1
  }
  return [...map.values()].sort((a, b) =>
    a.name.localeCompare(b.name, 'id', { numeric: true }),
  )
}

export function createPackageSubjectColumns(
  onView: (row: PackageSubjectRow) => void,
): DataTableColumnDef<PackageSubjectRow>[] {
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
      accessorKey: 'name',
      header: 'Mata Pelajaran',
      meta: { align: 'left', strong: true, mobile: 'title' },
    },
    {
      accessorKey: 'total',
      header: 'Jumlah Paket',
      size: 136,
      meta: {
        align: 'center',
        mobileLabel: 'Jumlah Paket',
        mobileValue: (row: PackageSubjectRow) =>
          row.total > 0 ? `${row.total} paket` : '-',
      },
      cell: ({ row }) =>
        row.original.total > 0
          ? h('span', { class: 'tabular-nums' }, `${row.original.total} paket`)
          : h('span', { class: 'text-muted-foreground' }, '-'),
    },
    {
      id: 'actions',
      header: 'Aksi',
      size: 72,
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          hideEdit: true,
          hideDelete: true,
          viewLabel: 'Lihat Paket',
          onView: () => onView(row.original),
        }),
    },
  ]
}
