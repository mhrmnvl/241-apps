import { h } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import type { FinalScoreItemDto } from '../types'

export interface FinalScoreDetailSection {
  no?: number
  type: string
  label: string
  average: number | null
  typeWeight: number
  items: FinalScoreItemDto[]
}

export const fmtDetailScore = (value: number | null | undefined) =>
  value === null || value === undefined
    ? '-'
    : new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 }).format(value)

export interface DetailColumnsContext {
  isExpanded: (section: FinalScoreDetailSection) => boolean
  toggleSection: (section: FinalScoreDetailSection) => void
  contribution: (section: FinalScoreDetailSection) => number | null
  contributionFormula: (section: FinalScoreDetailSection) => string
  averageWorking: (section: FinalScoreDetailSection) => string
}

const centerCol = (
  id: string,
  header: string,
  read: (row: FinalScoreDetailSection) => string | number,
): DataTableColumnDef<FinalScoreDetailSection> => ({
  id,
  header,
  enableSorting: false,
  meta: { align: 'center', mobileLabel: header, mobileValue: read },
  cell: ({ row }) => read(row.original),
})

export function buildFinalScoreDetailColumns(
  ctx: DetailColumnsContext,
): DataTableColumnDef<FinalScoreDetailSection>[] {
  return [
    {
      id: 'expand',
      header: '',
      enableSorting: false,
      size: 40,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) =>
        h(
          Button,
          {
            variant: 'ghost',
            size: 'icon-xs',
            class: '-ml-1.5 -mr-0.5',
            'aria-label': ctx.isExpanded(row.original)
              ? `Tutup rincian ${row.original.label}`
              : `Buka rincian ${row.original.label}`,
            'aria-expanded': ctx.isExpanded(row.original),
            onClick: (event: Event) => {
              event.stopPropagation()
              ctx.toggleSection(row.original)
            },
          },
          () => h(ctx.isExpanded(row.original) ? ChevronUp : ChevronDown),
        ),
    },
    {
      id: 'no',
      header: 'No',
      size: 48,
      enableSorting: false,
      meta: { align: 'center', mobile: 'hide', fixed: true },
      cell: ({ row }) => row.original.no ?? '',
    },
    {
      id: 'label',
      header: 'Jenis',
      enableSorting: false,
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => row.original.label,
    },
    centerCol('count', 'Jumlah Penilaian', (row) => row.items.length),
    centerCol('average', 'Rata-rata', (row) => fmtDetailScore(row.average)),
    centerCol('typeWeight', 'Bobot', (row) => fmtDetailScore(row.typeWeight)),
    centerCol('working', 'Perhitungan Rata-rata', ctx.averageWorking),
    {
      id: 'contribution',
      header: 'Nilai Akhir',
      enableSorting: false,
      meta: {
        align: 'center',
        mobileLabel: 'Nilai Akhir',
        mobileValue: (row: FinalScoreDetailSection) =>
          fmtDetailScore(ctx.contribution(row)),
      },
      cell: ({ row }) =>
        h(TooltipProvider, { delayDuration: 200 }, () =>
          h(Tooltip, null, () => [
            h(TooltipTrigger, { asChild: true }, () =>
              h('span', fmtDetailScore(ctx.contribution(row.original))),
            ),
            h(TooltipContent, { side: 'top' }, () =>
              ctx.contributionFormula(row.original),
            ),
          ]),
        ),
    },
  ]
}
