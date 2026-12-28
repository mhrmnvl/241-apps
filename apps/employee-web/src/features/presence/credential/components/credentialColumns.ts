import { h } from 'vue'
import { Ban } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariant } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { Credential, CredentialStatus } from '../types'

const STATUS_LABEL: Record<CredentialStatus, string> = {
  ACTIVE: 'Aktif',
  REVOKED: 'Dicabut',
  REPLACED: 'Diganti',
}

const STATUS_VARIANTS: Record<CredentialStatus, BadgeVariant> = {
  ACTIVE: 'success',
  REVOKED: 'destructive',
  REPLACED: 'secondary',
}

export function createCredentialColumns(
  canRevoke: boolean,
  onRevoke: (credential: Credential) => void,
): DataTableColumnDef<Credential>[] {
  const columns: DataTableColumnDef<Credential>[] = [
    {
      id: 'holderName',
      header: 'Nama',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h(
          'span',
          { class: 'font-medium' },
          row.original.holder.displayName ?? '-',
        ),
    },
    {
      id: 'username',
      header: 'Identitas',
      meta: { align: 'center' },
      cell: ({ row }) => row.original.holder.username,
    },
    {
      id: 'subjectType',
      header: 'Jenis',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(Badge, { variant: 'outline' }, () =>
          row.original.subjectType === 'STUDENT' ? 'Siswa' : 'Pegawai',
        ),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: STATUS_VARIANTS[row.original.status] },
          () => STATUS_LABEL[row.original.status],
        ),
    },
  ]

  if (canRevoke) {
    columns.push({
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const item = row.original
        if (item.status !== 'ACTIVE') return null
        return h(
          Button,
          {
            size: 'sm',
            variant: 'outline-destructive',
            onClick: () => onRevoke(item),
          },
          () => [h(Ban, { class: 'mr-1.5 size-4' }), 'Cabut Kartu'],
        )
      },
    })
  }

  return columns
}
