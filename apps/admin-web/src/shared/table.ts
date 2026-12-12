import type { VNodeChild } from 'vue'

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
