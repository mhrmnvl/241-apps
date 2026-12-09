export interface ColumnMetaAlign {
  align?: 'left' | 'center' | 'right'
  truncate?: boolean
  fixed?: boolean
  sortable?: boolean
  sortKind?: 'grade'
  sortValue?: (row: never) => string | number | null | undefined
  title?: (row: never) => string | null | undefined
}
