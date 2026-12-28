import { h } from 'vue'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Trash2 } from '@lucide/vue'
import type { MakeupParticipant } from '../types'
import {
  participantStatusLabel,
  participantStatusVariant,
  reasonLabel,
} from '../types'

export interface ParticipantColumnOptions {
  canRemove: boolean
  onRemove: (participant: MakeupParticipant) => void
}

const studentText = (participant: MakeupParticipant) =>
  participant.name == null && participant.nis == null
    ? 'Siswa tidak ditemukan'
    : [participant.name, participant.nis].filter(Boolean).join(' · ')

const reasonText = (participant: MakeupParticipant) =>
  [reasonLabel(participant.reason), participant.note]
    .filter(Boolean)
    .join(' · ')

export function buildParticipantColumns(
  options: ParticipantColumnOptions,
): DataTableColumnDef<MakeupParticipant>[] {
  return [
    {
      id: 'student',
      header: 'Siswa',
      meta: { align: 'left', strong: true },
      cell: ({ row }) => studentText(row.original),
    },
    {
      id: 'reason',
      header: 'Alasan',
      meta: { mobileLabel: 'Alasan', mobileValue: reasonText },
      cell: ({ row }) => reasonText(row.original),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileLabel: 'Status',
        mobileValue: (row: MakeupParticipant) =>
          participantStatusLabel(row.status),
      },
      cell: ({ row }) =>
        h(
          Badge,
          { variant: participantStatusVariant(row.original.status) },
          () => participantStatusLabel(row.original.status),
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      enableSorting: false,
      cell: ({ row }) =>
        options.canRemove &&
        (row.original.status === 'WAITING' ||
          row.original.status === 'SAT_REGULAR')
          ? h(ActionCell, {
              hideEdit: true,
              hideDelete: true,
              items: [
                {
                  label: 'Hapus',
                  icon: Trash2,
                  destructive: true,
                  onClick: () => options.onRemove(row.original),
                },
              ],
            })
          : null,
    },
  ]
}
