import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import type { Achievement, AchievementColumnActions } from '../types'

function textColumn(
  id: string,
  header: string,
  read: (row: Achievement) => string,
  align: 'left' | 'center' = 'center',
): DataTableColumnDef<Achievement> {
  return {
    id,
    header,
    meta: { align, mobileLabel: header, mobileValue: read },
    cell: ({ row }) => read(row.original),
  }
}

export function createAchievementColumns(
  actions: AchievementColumnActions,
): DataTableColumnDef<Achievement>[] {
  const columns: DataTableColumnDef<Achievement>[] = [
    {
      id: 'student',
      header: 'Siswa',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => actions.studentName(row.original),
    },
    textColumn('classroom', 'Kelas', actions.classroomCode),
    textColumn('name', 'Prestasi', (row) => row.name, 'left'),
    textColumn('field', 'Bidang', (row) => row.fieldName ?? '-'),
    textColumn('level', 'Tingkat Lomba', (row) => row.levelName ?? '-'),
    textColumn('rank', 'Peringkat', (row) => row.rank ?? '-'),
    textColumn('date', 'Tanggal', (row) => row.achievedOn ?? '-'),
  ]

  if (actions.canUpdate || actions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah',
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: `Hapus ${row.original.name}?`,
          deleteDescription: 'Prestasi ini tidak akan dicetak lagi di rapor.',
          onEdit: () => actions.onEdit(row.original),
          onDelete: (callbacks: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => actions.onDelete(row.original, callbacks),
        }),
    })
  }

  return columns
}
