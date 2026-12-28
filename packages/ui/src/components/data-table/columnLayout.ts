import type { RowData } from '@tanstack/vue-table'
import { metaOf } from './columnSorting'
import type { TableColumnOf } from './types'

type Part = 'header' | 'cell'

const EDGES = {
  header: {
    start:
      'border-r border-table-header-foreground/25 shadow-[4px_0_8px_-2px_rgba(0,0,0,0.10)]',
    end: 'border-l border-table-header-foreground/25 shadow-[-4px_0_8px_-2px_rgba(0,0,0,0.10)]',
  },
  cell: {
    start: 'border-r border-border shadow-[6px_0_10px_-2px_rgba(0,0,0,0.15)]',
    end: 'border-l border-border shadow-[-6px_0_10px_-2px_rgba(0,0,0,0.15)]',
  },
}

const ALIGN = {
  left: 'text-left',
  center: 'text-center',
  right: 'text-right',
}

export function alignClass<TData extends RowData>(
  column: TableColumnOf<TData>,
): string | null {
  const { align } = metaOf(column.columnDef)
  return align ? ALIGN[align] : null
}

export function columnClass<TData extends RowData>(
  column: TableColumnOf<TData>,
  part: Part,
) {
  const side = column.getIsPinned()
  const isEdge =
    side === 'end'
      ? column.getIsFirstColumn('end')
      : side === 'start' && column.getIsLastColumn('start')
  return [
    side && 'sticky z-10',
    side && (part === 'header' ? 'bg-table-header' : 'bg-inherit'),
    side && isEdge && EDGES[part][side],
    column.id === 'actions' && 'w-[1%] whitespace-nowrap text-center',
    metaOf(column.columnDef).truncate && 'w-full max-w-0 overflow-hidden',
    ['no', 'select'].includes(column.id) && 'w-[50px] px-4 text-center',
    alignClass(column),
  ]
}

export function columnStyle<TData extends RowData>(
  column: TableColumnOf<TData>,
  hasFixedPins: boolean,
) {
  const side = column.getIsPinned()
  const width = `${column.getSize()}px`
  if (!side) {
    return metaOf(column.columnDef).fixed
      ? { width, minWidth: width, maxWidth: width }
      : undefined
  }
  const offset =
    side === 'start'
      ? { left: `${column.getStart('start')}px` }
      : { right: `${column.getAfter('end')}px` }
  return hasFixedPins ? { ...offset, width, minWidth: width } : offset
}

export function rowClass(index: number, isClickable: boolean) {
  return [
    index % 2 === 0
      ? 'bg-card hover:bg-table-stripe-hover'
      : 'bg-table-stripe hover:bg-table-stripe-hover',
    isClickable && 'cursor-pointer',
  ]
}
