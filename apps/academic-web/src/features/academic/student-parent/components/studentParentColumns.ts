import type {
  DataTableColumnDef,
  DeleteActionCallbacks,
} from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { getParentRelationLabel } from '@/features/academic/parent'
import type { StudentParent, StudentParentColumnActions } from '../types'

const nikColumn: DataTableColumnDef<StudentParent> = {
  id: 'parentNik',
  header: 'NIK',
  cell: ({ row }) =>
    h('code', { class: 'text-xs' }, row.original.parent?.personal?.nik ?? '-'),
}

export function createStudentParentColumns(
  actions: StudentParentColumnActions,
): DataTableColumnDef<StudentParent>[] {
  const columns: DataTableColumnDef<StudentParent>[] = [
    {
      id: 'studentName',
      header: 'Nama Siswa',
      cell: ({ row }) =>
        h(
          'div',
          { class: 'font-medium' },
          row.original.student?.user?.profile?.name ?? '-',
        ),
    },
    {
      id: 'parentName',
      header: 'Nama Orang Tua',
      cell: ({ row }) => h('div', row.original.parent?.name ?? '-'),
    },
    ...(actions.canReadPersonal ? [nikColumn] : []),
    {
      id: 'relation',
      header: 'Hubungan',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () =>
          getParentRelationLabel(row.original.relation),
        ),
    },
    {
      id: 'isPrimary',
      header: 'Wali Utama',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: row.original.isPrimary ? 'default' : 'secondary' },
          () => (row.original.isPrimary ? 'Ya' : 'Tidak'),
        ),
    },
  ]

  if (actions.canUpdate || actions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Opsi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        return h(ActionCell, {
          hideEdit: !actions.canUpdate,
          hideDelete: !actions.canDelete,
          deleteTitle: 'Hapus relasi orang tua?',
          deleteDescription:
            'Tindakan ini tidak dapat dibatalkan. Data relasi orang tua akan dihapus secara permanen.',
          onEdit: () => actions.onEdit(item),
          onDelete: (payload: DeleteActionCallbacks) =>
            actions.onDelete(item, payload),
        })
      },
    })
  }

  return columns
}
