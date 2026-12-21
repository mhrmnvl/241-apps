import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { ArrowDown, ArrowUp } from '@lucide/vue'
import { typeLabel } from '@/features/exam-bank/types'
import type { ExamPackageItemView } from '../types'
import { markerLabel, markerVariant } from '../types'

export interface BuilderColumnOptions {
  canEdit: boolean
  total: number
  noteOf: (questionId: string) => string | undefined
  onOpen: (item: ExamPackageItemView) => void
  onMove: (item: ExamPackageItemView, direction: 'up' | 'down') => void
  onRemove: (
    item: ExamPackageItemView,
    controls: { closeAlert: () => void; setLoading: (state: boolean) => void },
  ) => void | Promise<void>
}

export function buildBuilderColumns(
  options: BuilderColumnOptions,
): DataTableColumnDef<ExamPackageItemView>[] {
  return [
    {
      id: 'position',
      header: 'No',
      enableSorting: false,
      meta: {
        align: 'center',
        sortable: false,
        mobileLabel: 'No',
        mobileValue: (row: ExamPackageItemView) => String(row.position),
      },
      cell: ({ row }) => h('span', String(row.original.position)),
    },
    {
      id: 'summary',
      header: 'Soal',
      enableSorting: false,
      meta: {
        align: 'left',
        sortable: false,
        strong: true,
        truncate: true,
      },
      cell: ({ row }) => {
        const note = options.noteOf(row.original.questionId)
        const summary = row.original.summary
        const summaryNode = summary
          ? h(Tooltip, { delayDuration: 300 }, () => [
              h(TooltipTrigger, { asChild: true }, () =>
                h('div', { class: 'truncate' }, summary),
              ),
              h(
                TooltipContent,
                {
                  side: 'top',
                  class: 'max-w-md whitespace-normal break-words',
                },
                () => summary,
              ),
            ])
          : h('div', '-')
        return h('div', { class: 'space-y-1' }, [
          summaryNode,
          note
            ? h(
                'p',
                {
                  class: 'text-control font-normal text-destructive',
                },
                `Catatan: ${note}`,
              )
            : null,
        ])
      },
    },
    {
      id: 'type',
      header: 'Jenis',
      enableSorting: false,
      meta: {
        align: 'center',
        sortable: false,
        mobileLabel: 'Jenis',
        mobileValue: (row: ExamPackageItemView) => typeLabel(row.type),
      },
      cell: ({ row }) => typeLabel(row.original.type),
    },
    {
      id: 'marker',
      header: 'Asal',
      enableSorting: false,
      meta: {
        align: 'center',
        sortable: false,
        mobileLabel: 'Asal',
        mobileValue: (row: ExamPackageItemView) => markerLabel(row.marker),
      },
      cell: ({ row }) =>
        h(Badge, { variant: markerVariant(row.original.marker) }, () =>
          markerLabel(row.original.marker),
        ),
    },
    {
      id: 'points',
      header: 'Poin',
      enableSorting: false,
      meta: {
        align: 'center',
        sortable: false,
        mobileLabel: 'Poin',
        mobileValue: (row: ExamPackageItemView) => String(row.points),
      },
      cell: ({ row }) => h('span', String(row.original.points)),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: options.canEdit ? 'Ubah' : 'Lihat',
          hideEdit: true,
          hideDelete: !options.canEdit,
          deleteTitle: 'Hapus soal?',
          deleteDescription:
            'Soal ini dihapus dari paket dan tidak bisa dikembalikan.',
          items: [
            ...(options.canEdit
              ? [
                  {
                    label: 'Naik',
                    icon: ArrowUp,
                    disabled: row.original.position <= 1,
                    onClick: () => options.onMove(row.original, 'up'),
                  },
                  {
                    label: 'Turun',
                    icon: ArrowDown,
                    disabled: row.original.position >= options.total,
                    onClick: () => options.onMove(row.original, 'down'),
                  },
                ]
              : []),
          ],
          onView: () => options.onOpen(row.original),
          onDelete: (controls: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            void options.onRemove(row.original, controls)
          },
        }),
    },
  ]
}
