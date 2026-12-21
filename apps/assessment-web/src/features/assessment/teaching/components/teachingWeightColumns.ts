import { h } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'

export interface WeightRow {
  id: string
  no: string
  name: string
  weight: string
  isGroup: boolean
  isChild: boolean
}

export function createTeachingWeightColumns(
  isExpanded: () => boolean,
  onToggle: (row: WeightRow) => void,
): DataTableColumnDef<WeightRow>[] {
  return [
    {
      id: 'expand',
      header: '',
      enableSorting: false,
      size: 40,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) =>
        row.original.isGroup
          ? h(
              Button,
              {
                variant: 'ghost',
                size: 'icon-xs',
                class: '-ml-1.5 -mr-0.5',
                'aria-label': isExpanded()
                  ? 'Tutup rincian Sumatif'
                  : 'Buka rincian Sumatif',
                'aria-expanded': isExpanded(),
                onClick: (event: Event) => {
                  event.stopPropagation()
                  onToggle(row.original)
                },
              },
              () => h(isExpanded() ? ChevronUp : ChevronDown),
            )
          : '',
    },
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => (row.original.isChild ? '' : row.original.no),
    },
    {
      id: 'name',
      header: 'Komponen',
      enableSorting: false,
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) =>
        row.original.isChild
          ? h('div', { class: 'flex gap-2 pl-4 font-normal' }, [
              h('span', { class: 'w-4 shrink-0' }, row.original.no),
              h('span', { class: 'min-w-0' }, row.original.name),
            ])
          : row.original.name,
    },
    {
      id: 'weight',
      header: 'Bobot',
      size: 112,
      enableSorting: false,
      meta: { align: 'center', mobileLabel: 'Bobot' },
      cell: ({ row }) => row.original.weight,
    },
  ]
}
