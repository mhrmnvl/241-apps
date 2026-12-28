import type { Cell, Column, Row, RowData } from '@tanstack/vue-table'
import type { ActiveFilter } from '../activeFilter'
import type {
  DataTableColumnDef,
  DataTableFeatures,
} from '../dataTableFeatures'

export interface DataTableSort {
  id: string
  desc: boolean
}

export interface DataTableProps<TData extends RowData> {
  columns: DataTableColumnDef<TData>[]
  data: TData[]
  totalItems?: number
  page?: number
  itemLabel?: string
  activeFilters?: ActiveFilter[]
  filterColumn?: string
  filterPlaceholder?: string
  hidePerPage?: boolean
  hidePagination?: boolean
  isLoading?: boolean
  pageSize?: number
  pinnedColumns?: { left?: string[]; right?: string[] }
  mobile?: 'table' | 'cards'
  rowClickable?: (row: TData) => boolean
  rowExpanded?: (row: TData) => boolean
  sort?: DataTableSort | null
}

export interface DataTableEmits<TData extends RowData> {
  selectionChange: [rows: TData[]]
  'update:page': [page: number]
  'update:page-size': [pageSize: number]
  rowClick: [row: TData]
  'update:sort': [sort: DataTableSort | null]
}

export type TableColumnOf<TData extends RowData> = Column<
  DataTableFeatures,
  TData,
  unknown
>
export type TableRowOf<TData extends RowData> = Row<DataTableFeatures, TData>
export type TableCellOf<TData extends RowData> = Cell<
  DataTableFeatures,
  TData,
  unknown
>
