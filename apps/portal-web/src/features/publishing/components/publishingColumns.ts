import { h } from 'vue'
import { Archive, ArrowDownToLine, RotateCcw, Send } from '@lucide/vue'
import {
  ActionCell,
  confirmedDelete,
  type TableColumn,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { PUBLISH_STATUS_LABELS } from '@/shared/publishStatus'
import type { PublishableItem } from '../types'

export interface PublishingColumnOptions<Item extends PublishableItem> {
  noun: string
  describe: (item: Item) => string
  canUpdate: boolean
  canPublish: boolean
  canDelete: boolean
  onEdit: (item: Item) => void
  onPublish: (item: Item) => void
  onUnpublish: (item: Item) => void
  onArchive: (item: Item) => void
  onRestore: (item: Item) => void
  onDelete: (item: Item) => Promise<void>
}

function statusBadge({ deletedAt, status }: PublishableItem) {
  if (deletedAt) {
    return h(Badge, { variant: 'destructive' }, () => 'Terhapus')
  }
  return h(
    Badge,
    { variant: status === 'PUBLISHED' ? 'success' : 'secondary' },
    () => PUBLISH_STATUS_LABELS[status],
  )
}

function publishActions<Item extends PublishableItem>(
  item: Item,
  options: PublishingColumnOptions<Item>,
) {
  if (!options.canPublish) return []
  const isDraft = item.status === 'DRAFT' || item.status === 'ARCHIVED'
  if (isDraft) {
    return [
      {
        label: 'Terbitkan',
        icon: Send,
        onClick: () => options.onPublish(item),
      },
    ]
  }
  return [
    {
      label: 'Tarik ke draf',
      icon: ArrowDownToLine,
      onClick: () => options.onUnpublish(item),
    },
    {
      label: 'Arsipkan',
      icon: Archive,
      onClick: () => options.onArchive(item),
    },
  ]
}

function actionCell<Item extends PublishableItem>(
  item: Item,
  options: PublishingColumnOptions<Item>,
) {
  if (item.deletedAt) {
    const restore = {
      label: 'Pulihkan',
      icon: RotateCcw,
      onClick: () => options.onRestore(item),
    }
    return h(ActionCell, {
      hideEdit: true,
      hideDelete: true,
      items: options.canDelete ? [restore] : [],
    })
  }
  return h(ActionCell, {
    editLabel: 'Ubah',
    deleteLabel: 'Hapus',
    hideEdit: !options.canUpdate,
    hideDelete: !options.canDelete,
    deleteTitle: `Hapus ${options.describe(item)}?`,
    deleteDescription: `${options.noun} tidak lagi tampil di portal dan dapat dipulihkan dari tempat sampah.`,
    items: publishActions(item, options),
    onEdit: () => options.onEdit(item),
    onDelete: confirmedDelete(() => options.onDelete(item)),
  })
}

export function createPublishingColumns<Item extends PublishableItem>(
  options: PublishingColumnOptions<Item>,
): TableColumn<Item>[] {
  return [
    {
      id: 'status',
      header: 'Status',
      meta: { mobileLabel: 'Status' },
      cell: ({ row }) => statusBadge(row.original),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) => actionCell(row.original, options),
    },
  ]
}
