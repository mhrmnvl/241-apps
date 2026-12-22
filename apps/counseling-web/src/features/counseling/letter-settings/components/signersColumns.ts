import type { TableColumn } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { Star } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import AuthenticatedAssetImage from '@/shared/components/AuthenticatedAssetImage.vue'
import { SIGNER_ROLE_SLOT_LABELS } from '@/shared/labels'
import type { LetterSigner } from '../types'

export interface SignerColumnHandlers {
  onEdit: (signer: LetterSigner) => void
  onSetDefault: (signer: LetterSigner) => void
  onDelete: (signer: LetterSigner) => Promise<boolean>
}

export function createSignerColumns(
  handlers: SignerColumnHandlers,
): TableColumn<LetterSigner>[] {
  return [
    {
      accessorKey: 'name',
      header: 'Penandatangan',
      meta: { strong: true, mobile: 'title' },
      cell: ({ row }) =>
        h('div', { class: 'flex flex-col gap-0.5' }, [
          h('span', { class: 'font-medium' }, row.original.name),
          h(
            'span',
            { class: 'text-xs text-muted-foreground' },
            [
              row.original.title,
              row.original.nip ? `NIP ${row.original.nip}` : null,
            ]
              .filter(Boolean)
              .join(' · '),
          ),
        ]),
    },
    {
      accessorKey: 'roleSlot',
      header: 'Jabatan Slot',
      meta: {
        mobileLabel: 'Slot Jabatan',
        mobileValue: (row) => SIGNER_ROLE_SLOT_LABELS[row.roleSlot],
      },
      cell: ({ row }) => SIGNER_ROLE_SLOT_LABELS[row.original.roleSlot],
    },
    {
      id: 'signature',
      header: 'Tanda Tangan',
      enableSorting: false,
      meta: { mobileLabel: 'Tanda Tangan' },
      cell: ({ row }) =>
        row.original.signatureAttachmentId
          ? h(AuthenticatedAssetImage, {
              attachmentId: row.original.signatureAttachmentId,
              alt: `Tanda tangan ${row.original.name}`,
              imgClass: 'h-10 w-auto rounded border bg-card p-1 object-contain',
            })
          : h('span', { class: 'text-xs text-muted-foreground' }, 'Belum ada'),
    },
    {
      accessorKey: 'isDefault',
      header: 'Status',
      meta: { align: 'center', mobileLabel: 'Status' },
      cell: ({ row }) =>
        h(
          'div',
          { class: 'flex flex-wrap items-center justify-center gap-1' },
          [
            row.original.isDefault
              ? h(Badge, { variant: 'info' }, () => 'Default Slot')
              : null,
            h(
              Badge,
              { variant: row.original.isActive ? 'success' : 'secondary' },
              () => (row.original.isActive ? 'Aktif' : 'Nonaktif'),
            ),
          ],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(ActionCell, {
          editLabel: 'Ubah / Unggah TTD',
          deleteLabel: 'Hapus',
          deleteTitle: 'Hapus penandatangan?',
          deleteDescription: `Penandatangan "${row.original.name}" akan dihapus dari daftar aktif.`,
          items: row.original.isDefault
            ? []
            : [
                {
                  label: 'Jadikan Default Slot',
                  icon: Star,
                  onClick: () => handlers.onSetDefault(row.original),
                },
              ],
          onEdit: () => handlers.onEdit(row.original),
          onDelete: async ({
            closeAlert,
            setLoading,
          }: {
            closeAlert: () => void
            setLoading: (state: boolean) => void
          }) => {
            setLoading(true)
            try {
              await handlers.onDelete(row.original)
              setLoading(false)
              closeAlert()
            } catch {
              setLoading(false)
            }
          },
        }),
    },
  ]
}
