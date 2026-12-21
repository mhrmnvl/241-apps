import { h } from 'vue'
import { ChevronDown, ChevronUp } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'

export interface ScoreStatusRow {
  key: string
  no: string
  name: string
  teacher: string
  status: 'SENT' | 'UNSENT_CHANGES' | 'NOT_SENT' | null
  isGroup: boolean
  isChild: boolean
  children: ScoreStatusRow[]
}

const STATUS_META: Record<
  Exclude<ScoreStatusRow['status'], null>,
  { label: string; variant: BadgeVariants['variant'] }
> = {
  SENT: { label: 'Terkirim', variant: 'success' },
  UNSENT_CHANGES: { label: 'Perlu Kirim Ulang', variant: 'warning' },
  NOT_SENT: { label: 'Belum Terkirim', variant: 'destructive' },
}

export function createHomeroomScoreStatusColumns(options: {
  isExpanded: (row: ScoreStatusRow) => boolean
  onToggle: (row: ScoreStatusRow) => void
}): DataTableColumnDef<ScoreStatusRow>[] {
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
                'aria-label': options.isExpanded(row.original)
                  ? `Tutup ${row.original.name}`
                  : `Buka ${row.original.name}`,
                'aria-expanded': options.isExpanded(row.original),
                onClick: (event: Event) => {
                  event.stopPropagation()
                  options.onToggle(row.original)
                },
              },
              () =>
                h(options.isExpanded(row.original) ? ChevronUp : ChevronDown),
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
      header: 'Mata Pelajaran',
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
      id: 'teacher',
      header: 'Guru Pengampu',
      enableSorting: false,
      meta: { align: 'left', mobileLabel: 'Guru Pengampu' },
      cell: ({ row }) => (row.original.isGroup ? '' : row.original.teacher),
    },
    {
      id: 'status',
      header: 'Status Nilai',
      size: 160,
      enableSorting: false,
      meta: { align: 'center', mobileLabel: 'Status Nilai' },
      cell: ({ row }) => {
        if (row.original.isGroup || !row.original.status) return ''
        const meta = STATUS_META[row.original.status]
        return h(Badge, { variant: meta.variant }, () => meta.label)
      },
    },
  ]
}
