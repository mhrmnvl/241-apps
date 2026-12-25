import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { ActionCell, confirmedDelete } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { ReferenceFieldDescriptor, ReferenceRecord } from '../types'

export interface BuildReferenceColumnsOptions<T extends ReferenceRecord> {
  fields: readonly ReferenceFieldDescriptor[]
  entityLabel: {
    singular: string
    plural: string
  }
  permissions: {
    canUpdate: boolean
    canDelete: boolean
  }
  onEdit: (item: T) => void
  onDelete: (item: T) => Promise<void>
}

export function buildReferenceColumns<T extends ReferenceRecord>(
  options: BuildReferenceColumnsOptions<T>,
): DataTableColumnDef<T>[] {
  const firstTextKey = options.fields.find(
    (field) => field.kind === 'text',
  )?.key

  const columns: DataTableColumnDef<T>[] = options.fields.map((field) => {
    if (field.kind === 'boolean') {
      return {
        accessorKey: field.key,
        header: field.label,
        meta: { align: 'center', mobileLabel: field.label },
        cell: ({ row }) => {
          const active = Boolean(row.original[field.key])
          return h(
            'div',
            { class: 'flex justify-center' },
            h(Badge, { variant: active ? 'outline' : 'secondary' }, () =>
              active
                ? (field.trueLabel ?? 'Aktif')
                : (field.falseLabel ?? 'Tidak Aktif'),
            ),
          )
        },
      }
    }

    if (field.kind === 'number') {
      return {
        accessorKey: field.key,
        header: field.label,
        meta: { align: 'center', mobileLabel: field.label },
        cell: ({ row }) => {
          const value = row.original[field.key]
          return value === null || value === undefined ? '-' : String(value)
        },
      }
    }

    const { options: choices } = field
    if (choices) {
      return {
        accessorKey: field.key,
        header: field.label,
        meta: { align: 'center', mobileLabel: field.label },
        cell: ({ row }) =>
          choices.find((choice) => choice.value === row.original[field.key])
            ?.label ?? '-',
      }
    }

    const isTitle = field.key === firstTextKey
    return {
      accessorKey: field.key,
      header: field.label,
      meta: isTitle
        ? { align: 'left', strong: true, mobile: 'title' }
        : { align: 'left', mobileLabel: field.label },
    }
  })

  if (options.permissions.canUpdate || options.permissions.canDelete) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      enableHiding: false,
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        const labelValue = firstTextKey ? item[firstTextKey] : undefined
        const displayName =
          typeof labelValue === 'string' && labelValue.length > 0
            ? labelValue
            : options.entityLabel.singular.toLowerCase()

        return h(ActionCell, {
          hideEdit: !options.permissions.canUpdate,
          hideDelete: !options.permissions.canDelete,
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          deleteTitle: `Hapus ${options.entityLabel.singular}?`,
          deleteDescription: `Apakah Anda yakin ingin menghapus ${displayName}? Tindakan ini tidak dapat dibatalkan.`,
          onEdit: () => options.onEdit(item),
          onDelete: confirmedDelete(() => options.onDelete(item)),
        })
      },
    })
  }

  return columns
}
