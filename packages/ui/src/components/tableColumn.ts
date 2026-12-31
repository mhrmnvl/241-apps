import { h } from 'vue'
import type { VNodeChild } from 'vue'
import type { DataTableColumnDef } from './dataTableFeatures'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'

export interface ActionQuestion {
  title: string
  description: string
}

export interface DeleteActionCallbacks {
  closeAlert: () => void
  setLoading: (state: boolean) => void
  setError?: (message: string) => void
}

export function confirmedDelete<T>(run: () => Promise<T>) {
  return async ({ closeAlert, setLoading }: DeleteActionCallbacks) => {
    setLoading(true)
    try {
      await run()
      setLoading(false)
      closeAlert()
    } catch {
      setLoading(false)
    }
  }
}

export interface TableColumnMeta<TData extends object> {
  align?: 'left' | 'center' | 'right'
  truncate?: boolean
  fixed?: boolean
  sortable?: boolean
  sortKind?: 'grade'
  strong?: boolean
  mobile?: 'hide' | 'title'
  mobileLabel?: string
  mobileValue?: (row: TData) => string | number | null | undefined
  sortValue?: (row: TData) => string | number | null | undefined
  title?: (row: TData) => string | null | undefined
}

export interface TableColumn<TData extends object> {
  id?: string
  accessorKey?: Extract<keyof TData, string>
  accessorFn?: (row: TData) => string | number | boolean | null | undefined
  header: string
  enableSorting?: boolean
  meta?: TableColumnMeta<TData>
  cell?: (context: { row: { original: TData; index: number } }) => VNodeChild
}

export function createPersonColumn<T extends object>(
  id: string,
  header: string,
  name: (row: T) => string | null | undefined,
): TableColumn<T> {
  const shown = (row: T) => name(row) || '-'
  return {
    id,
    header,
    enableSorting: false,
    meta: { mobileLabel: header, mobileValue: shown },
    cell: ({ row }) => shown(row.original),
  }
}

export interface ExternalSelectColumnOptions<T extends { id: string }> {
  rows: () => T[]
  isSelected: (id: string) => boolean
  toggleOne: (row: T, checked: boolean) => void
  toggleAllVisible: (checked: boolean) => void
  ariaLabelAll?: string
  ariaLabelRow?: string
}

export function createExternalSelectColumn<T extends { id: string }>(
  options: ExternalSelectColumnOptions<T>,
): DataTableColumnDef<T> {
  return {
    id: 'select',
    enableSorting: false,
    enableHiding: false,
    size: 40,
    header: () => {
      const visible = options.rows()
      const selectedCount = visible.filter((row) =>
        options.isSelected(row.id),
      ).length
      const allSelected = visible.length > 0 && selectedCount === visible.length
      const someSelected = selectedCount > 0 && selectedCount < visible.length
      const modelValue: boolean | 'indeterminate' = allSelected
        ? true
        : someSelected
          ? 'indeterminate'
          : false
      return h(Checkbox, {
        modelValue,
        disabled: visible.length === 0,
        'aria-label':
          options.ariaLabelAll ?? 'Pilih semua baris di halaman ini',
        'onUpdate:modelValue': (value: boolean | 'indeterminate') => {
          options.toggleAllVisible(value === true)
        },
      })
    },
    cell: ({ row }) =>
      h(Checkbox, {
        modelValue: options.isSelected(row.original.id),
        'aria-label': options.ariaLabelRow ?? 'Pilih baris',
        'onUpdate:modelValue': (value: boolean | 'indeterminate') => {
          options.toggleOne(row.original, value === true)
        },
      }),
  }
}
