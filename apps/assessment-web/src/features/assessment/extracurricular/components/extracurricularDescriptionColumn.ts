import { h } from 'vue'
import { MessageSquarePlus, Pencil } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Input } from '@mts241alikhlash/ui/input'
import type { ExtracurricularScore } from '../types'

export function createExtracurricularDescriptionColumn(options: {
  canManage: () => boolean
  onUpdate: (enrollmentId: string, patch: Partial<ExtracurricularScore>) => void
  onEditDescription?: (row: ExtracurricularScore) => void
}): DataTableColumnDef<ExtracurricularScore> {
  if (!options.onEditDescription) {
    return {
      id: 'description',
      header: 'Deskripsi',
      size: 480,
      minSize: 360,
      enableSorting: false,
      meta: { align: 'left', mobileLabel: 'Deskripsi' },
      cell: ({ row }) =>
        h(Input, {
          modelValue: row.original.description ?? '',
          maxlength: 500,
          class: 'min-w-80',
          disabled: !options.canManage(),
          'aria-label': `Deskripsi ${row.original.studentName ?? ''}`,
          'data-row-click-ignore': '',
          'onUpdate:modelValue': (v: string | number) =>
            options.onUpdate(row.original.enrollmentId, {
              description: String(v) || null,
            }),
        }),
    }
  }

  return {
    id: 'description',
    header: 'Deskripsi',
    enableSorting: false,
    meta: { align: 'left', mobileLabel: 'Deskripsi' },
    cell: ({ row }) => {
      const item = row.original
      const text = item.description?.trim() ?? ''
      if (!options.canManage()) {
        return h(
          'span',
          {
            class: text
              ? 'block min-w-56 whitespace-normal break-words text-control normal-nums'
              : 'text-control text-muted-foreground',
          },
          text || '-',
        )
      }
      if (!text) {
        return h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'sm',
            class: 'text-muted-foreground',
            onClick: () => options.onEditDescription?.(item),
          },
          () => [h(MessageSquarePlus), 'Tambah'],
        )
      }
      return h('div', { class: 'flex w-full min-w-56 items-start gap-1.5' }, [
        h(
          'span',
          {
            class:
              'min-w-0 flex-1 whitespace-normal break-words text-left text-control normal-nums',
          },
          text,
        ),
        h(
          Button,
          {
            type: 'button',
            variant: 'ghost',
            size: 'icon-xs',
            class: 'shrink-0',
            'aria-label': `Ubah deskripsi ${item.studentName ?? ''}`,
            onClick: () => options.onEditDescription?.(item),
          },
          () => h(Pencil),
        ),
      ])
    },
  }
}
