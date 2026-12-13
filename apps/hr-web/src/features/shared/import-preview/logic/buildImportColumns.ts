import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { AlertCircle, AlertTriangle, CheckCircle2 } from '@lucide/vue'
import { Switch } from '@mts241alikhlash/ui/switch'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'
import {
  renderImportCellWithError,
  renderImportTooltip,
  type ImportCellValue,
} from './importCellRenderer'

const IDENTIFIER_ERROR_ALIASES = ['username', 'identifier', 'identitas']
const PASSWORD_ERROR_ALIASES = ['password', 'kata sandi']

export interface BuildImportColumnsOptions {
  descriptors: ImportColumnDescriptor[]
  actions: Record<number, 'update' | 'skip'>
  loading: boolean
  onActionChange: (row: number, action: 'update' | 'skip') => void
}

function readField<TData>(
  row: ImportPreviewRow<TData>,
  key: string,
): ImportCellValue {
  if (!row.data || typeof row.data !== 'object') return undefined
  const value = (row.data as Record<string, ImportCellValue>)[key]
  return value
}

export function buildImportColumns<TData>(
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
      const resolved = readField(row.original, 'identifier')
      const value =
        resolved === undefined || resolved === ''
          ? row.original.identifier
          : resolved
      return renderImportCellWithError(
        row.original,
        descriptors,
        IDENTIFIER_ERROR_ALIASES,
        value,
      )
    },
  }

  const dataColumns: DataTableColumnDef<ImportPreviewRow<TData>>[] =
    descriptors.map((descriptor) => ({
      id: descriptor.key,
      header: descriptor.header,
      meta: { align: descriptor.align },
      cell: ({ row }) => {
        const rawValue = readField(row.original, descriptor.key)
        const displayValue =
          descriptor.valueMap && typeof rawValue === 'string'
            ? (descriptor.valueMap[rawValue] ?? rawValue)
            : rawValue
        return renderImportCellWithError(
          row.original,
          descriptors,
          descriptor.errorAliases ?? [descriptor.key],
          displayValue,
        )
      },
    }))

  const passwordColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    id: 'password',
    header: 'Kata Sandi',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const val = readField(row.original, 'password')
      if (row.original.status !== 'SUCCESS' && val) {
        return renderImportTooltip(
          h(
            'div',
            {
              class:
                'flex w-full cursor-help items-center justify-center gap-1',
            },
            [
              h('span', { class: 'text-muted-foreground' }, '******'),
              h(AlertTriangle, { class: 'h-4 w-4 shrink-0 text-warning' }),
            ],
          ),
          'Kata Sandi tidak dapat diperbarui',
        )
      }
      return renderImportCellWithError(
        row.original,
        descriptors,
        PASSWORD_ERROR_ALIASES,
        val,
      )
    },
  }

  const actionsColumn: DataTableColumnDef<ImportPreviewRow<TData>> = {
    id: 'actions',
    header: 'Ubah',
    meta: { align: 'center' },
    cell: ({ row }) => {
      const r = row.original.row
      if (row.original.status === 'FAILED') {
        return renderImportTooltip(
          h(
            'div',
            { class: 'flex w-full cursor-help items-center justify-center' },
            [h(AlertCircle, { class: 'h-5 w-5 shrink-0 text-destructive' })],
          ),
          'Tidak akan diimpor',
          'max-w-[280px] text-xs z-50 break-words',
        )
      }
      if (row.original.status === 'SUCCESS') {
        return renderImportTooltip(
          h(
            'div',
            { class: 'flex w-full cursor-help items-center justify-center' },
            [h(CheckCircle2, { class: 'h-5 w-5 shrink-0 text-success' })],
          ),
          'Data baru',
          'max-w-[280px] text-xs z-50 break-words',
        )
      }
      const isUpdate = actions[r] === 'update'
      return h('div', { class: 'flex items-center justify-center' }, [
        renderImportTooltip(
          h('div', { class: 'flex items-center' }, [
            h(Switch, {
              modelValue: isUpdate,
              disabled: loading,
              'onUpdate:modelValue': (val: boolean) =>
                onActionChange(r, val ? 'update' : 'skip'),
            }),
          ]),
          isUpdate ? 'Perbarui' : 'Lewati',
          'max-w-[280px] text-xs z-50 break-words',
        ),
      ])
    },
  }

  return [
    rowColumn,
    identifierColumn,
    ...dataColumns,
    passwordColumn,
    actionsColumn,
  ]
}
