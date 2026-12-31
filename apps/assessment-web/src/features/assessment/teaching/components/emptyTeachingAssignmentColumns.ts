import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { EmptyTeachingAssignment } from '../types'

export function emptyTeachingAssignmentColumns(
  ask: (row: EmptyTeachingAssignment) => void,
  busy: boolean,
): DataTableColumnDef<EmptyTeachingAssignment>[] {
  return [
    {
      id: 'teacherName',
      header: 'Guru',
      enableSorting: false,
      meta: { mobile: 'title', strong: true },
      cell: ({ row }) => row.original.teacherName,
    },
    {
      id: 'classroomCode',
      header: 'Kelas',
      enableSorting: false,
      cell: ({ row }) => row.original.classroomCode,
    },
    {
      id: 'subjectName',
      header: 'Mata Pelajaran',
      enableSorting: false,
      cell: ({ row }) => {
        const { subjectName, pending } = row.original
        if (!pending) return subjectName
        return h(
          'div',
          { class: 'flex flex-col items-start gap-1 whitespace-normal' },
          [
            subjectName,
            h(Badge, { variant: 'warning' }, () => 'Penghapusan tertunda'),
            'Rapor kelas ini belum bisa diterbitkan. Tekan Hapus lagi untuk menyelesaikan penghapusan.',
          ],
        )
      },
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      size: 100,
      cell: ({ row }) =>
        h(
          Button,
          {
            variant: 'outline-destructive',
            size: 'sm',
            disabled: busy,
            onClick: () => ask(row.original),
          },
          () => 'Hapus',
        ),
    },
  ]
}
