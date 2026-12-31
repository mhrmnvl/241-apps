import { h } from 'vue'
import type { TableColumn } from '@mts241alikhlash/ui'
import { STORY_KIND_LABELS } from '../kinds'
import type { StoryAdmin } from '../types'

export const storyColumns: TableColumn<StoryAdmin>[] = [
  {
    accessorKey: 'name',
    header: 'Nama',
    meta: { strong: true, mobile: 'title' },
  },
  {
    accessorKey: 'kind',
    header: 'Jenis',
    meta: { mobileLabel: 'Jenis' },
    cell: ({ row }) => STORY_KIND_LABELS[row.original.kind],
  },
  {
    accessorKey: 'detail',
    header: 'Keterangan',
    meta: { mobileLabel: 'Keterangan' },
  },
  {
    accessorKey: 'body',
    header: 'Cerita',
    meta: { mobileLabel: 'Cerita' },
    cell: ({ row }) =>
      h(
        'span',
        { class: 'line-clamp-2 max-w-md whitespace-normal' },
        row.original.body,
      ),
  },
]
