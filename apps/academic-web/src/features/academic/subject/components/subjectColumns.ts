import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ArrowDown, ArrowUp } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { MoveDirection, SubjectRow } from '../services/subjectBlocks'

export interface SubjectColumnOptions {
  isMoving: boolean
  canUpdate: boolean
  canDelete: boolean
  onMove: (row: SubjectRow, direction: MoveDirection) => void
  onEdit: (row: SubjectRow) => void
  onDelete: (row: SubjectRow, callbacks: DeleteActionCallbacks) => Promise<void>
}

function moveButton(
  row: SubjectRow,
  direction: MoveDirection,
  onMove: SubjectColumnOptions['onMove'],
) {
  const isUp = direction === -1
  return h(
    Button,
    {
      type: 'button',
      variant: 'outline',
      size: 'icon-sm',
      disabled: isUp ? row.isFirst : row.isLast,
      'aria-label': `${isUp ? 'Naikkan' : 'Turunkan'} ${row.name}`,
      'data-move': `${row.key}:${direction}`,
      onClick: () => onMove(row, direction),
    },
    () => h(isUp ? ArrowUp : ArrowDown),
  )
}

function rowActions(row: SubjectRow, options: SubjectColumnOptions) {
  const canDelete = row.group ? options.canUpdate : options.canDelete
  if (!options.canUpdate && !canDelete) return ''
  return h(ActionCell, {
    hideEdit: !options.canUpdate,
    hideDelete: !canDelete,
    deleteTitle: row.group ? 'Hapus Kelompok?' : 'Hapus Mata Pelajaran?',
    deleteDescription: row.group
      ? `Kelompok ${row.name} akan dihapus. Kelompok yang masih berisi mata pelajaran tidak dapat dihapus.`
      : 'Data mata pelajaran ini akan dihapus secara permanen.',
    onEdit: () => options.onEdit(row),
    onDelete: (callbacks: DeleteActionCallbacks) =>
      options.onDelete(row, callbacks),
  })
}

export function createSubjectColumns(
  options: SubjectColumnOptions,
): DataTableColumnDef<SubjectRow>[] {
  const columns: DataTableColumnDef<SubjectRow>[] = [
    {
      id: 'name',
      header: 'Nama Mata Pelajaran',
      enableSorting: false,
      meta: { align: 'left', mobile: 'title' },
      cell: ({ row }) =>
        h(
          'span',
          {
            class: row.original.group
              ? 'font-semibold'
              : row.original.isChild && 'pl-4',
          },
          row.original.name,
        ),
    },
    {
      id: 'code',
      header: 'Kode',
      enableSorting: false,
      meta: { align: 'center', mobileLabel: 'Kode' },
      cell: ({ row }) => (row.original.group ? '' : (row.original.code ?? '-')),
    },
  ]
  if (options.isMoving) {
    columns.push({
      id: 'order',
      header: 'Urutan',
      enableSorting: false,
      meta: { align: 'center', mobileLabel: 'Urutan' },
      cell: ({ row }) =>
        h('div', { class: 'flex justify-center gap-1' }, [
          moveButton(row.original, -1, options.onMove),
          moveButton(row.original, 1, options.onMove),
        ]),
    })
  } else if (options.canUpdate || options.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      cell: ({ row }) => rowActions(row.original, options),
    })
  }
  return columns
}
