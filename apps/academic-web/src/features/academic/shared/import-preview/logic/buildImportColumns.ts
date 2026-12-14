import type { DataTableColumnDef } from '@/shared/table'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'
import {
  readFieldValue,
  renderActionCell,
  renderCellWithError,
  renderMaskedPasswordCell,
  toDisplayText,
} from './importCellRenderers'

const IDENTIFIER_ERROR_ALIASES = ['username', 'identifier', 'identitas']
const PASSWORD_ERROR_ALIASES = ['password', 'kata sandi']

export interface BuildImportColumnsOptions {
  descriptors: ImportColumnDescriptor[]
  actions: Record<number, 'update' | 'skip'>
  loading: boolean
  onActionChange: (row: number, action: 'update' | 'skip') => void
}

export function buildImportColumns<TData extends object>(
  options: BuildImportColumnsOptions,
): DataTableColumnDef<ImportPreviewRow<TData>>[] {
  const { descriptors, actions, loading, onActionChange } = options

  const rowColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    accessorKey: 'row',
    header: 'Baris',
    meta: { align: 'center' },
    cell: ({ row }) => row.original.row,
  }

  const identifierColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    id: 'identifier',
    header: 'Identifier',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const resolved = readFieldValue(row.original.data, 'identifier')
      const value =
        resolved === undefined || resolved === ''
          ? row.original.identifier
          : resolved
      return renderCellWithError(
        row.original,
        descriptors,
        IDENTIFIER_ERROR_ALIASES,
        toDisplayText(value),
      )
    },
  }

  const dataColumns: DataTableColumnDef<ImportPreviewRow<TData>>[] =
    descriptors.map((descriptor) => ({
      id: descriptor.key,
      header: descriptor.header,
      meta: { align: descriptor.align },
      cell: ({ row }) => {
        const rawValue = readFieldValue(row.original.data, descriptor.key)
        const displayValue =
          descriptor.valueMap && typeof rawValue === 'string'
            ? (descriptor.valueMap[rawValue] ?? rawValue)
            : rawValue
        return renderCellWithError(
          row.original,
          descriptors,
          descriptor.errorAliases ?? [descriptor.key],
          toDisplayText(displayValue),
        )
      },
    }))

  const passwordColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    id: 'password',
    header: 'Kata Sandi',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const val = readFieldValue(row.original.data, 'password')
      if (row.original.status !== 'SUCCESS' && val) {
        return renderMaskedPasswordCell()
      }
      return renderCellWithError(
        row.original,
        descriptors,
        PASSWORD_ERROR_ALIASES,
        toDisplayText(val),
      )
    },
  }

  const actionsColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    id: 'actions',
    header: 'Ubah',
    meta: { align: 'center' },
    cell: ({ row }) =>
      renderActionCell(row.original, actions, loading, onActionChange),
  }

  return [
    rowColumn,
    identifierColumn,
    ...dataColumns,
    passwordColumn,
    actionsColumn,
  ]
}
