import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ActionCell, type DataTableColumnDef } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { h } from 'vue'
import type { DecisionActionKind, DecisionRowDto, DecisionTab } from '../types'

interface BuildDecisionColumnsOptions {
  tab: DecisionTab
  canDecide: boolean
  selected: string[]
  allSelected: boolean
  onToggle: (applicationId: string, checked: boolean) => void
  onToggleAll: (checked: boolean) => void
  onView: (applicationId: string) => void
  onAction: (kind: DecisionActionKind, row: DecisionRowDto) => void
}

export function buildDecisionColumns(
  options: BuildDecisionColumnsOptions,
): DataTableColumnDef<DecisionRowDto>[] {
  const isWaiting = options.tab === 'waiting'

  const selectCol: DataTableColumnDef<DecisionRowDto>[] =
    options.canDecide && isWaiting
      ? [
          {
            id: 'select',
            header: () =>
              h(Checkbox, {
                modelValue: options.allSelected,
                'aria-label': 'Pilih semua',
                'onUpdate:modelValue': (checked: boolean | 'indeterminate') =>
                  options.onToggleAll(checked === true),
              }),
            cell: ({ row }) =>
              h(Checkbox, {
                modelValue: options.selected.includes(
                  row.original.applicationId,
                ),
                'aria-label': `Pilih ${row.original.applicantName}`,
                'onUpdate:modelValue': (checked: boolean | 'indeterminate') =>
                  options.onToggle(
                    row.original.applicationId,
                    checked === true,
                  ),
              }),
            meta: { align: 'left' },
            enableSorting: false,
          },
        ]
      : []

  const baseCols: DataTableColumnDef<DecisionRowDto>[] = [
    {
      accessorKey: 'registrationNumber',
      header: 'No. Pendaftaran',
      meta: { align: 'center' },
    },
    {
      accessorKey: 'applicantName',
      header: 'Nama Pendaftar',
      meta: { align: 'left', strong: true },
    },
    {
      accessorKey: 'waveName',
      header: 'Gelombang',
      meta: { align: 'center' },
    },
  ]

  const middleCols: DataTableColumnDef<DecisionRowDto>[] = isWaiting
    ? [
        {
          id: 'verifiedAt',
          header: 'Tgl Verifikasi',
          meta: { align: 'center' },
          cell: ({ row }) => formatDate(row.original.verifiedAt),
        },
      ]
    : [
        {
          id: 'decisionNote',
          header: 'Catatan Keputusan',
          meta: { align: 'left' },
          cell: ({ row }) => row.original.decisionNote || '-',
        },
        {
          id: 'decidedAt',
          header: 'Diputuskan',
          meta: { align: 'center' },
          cell: ({ row }) => formatDate(row.original.decidedAt),
        },
      ]

  const actionCol: DataTableColumnDef<DecisionRowDto> = {
    id: 'actions',
    header: 'Aksi',
    meta: { align: 'center' },
    enableSorting: false,
    cell: ({ row }) => {
      const item = row.original
      const canCancelAccept = options.canDecide && item.status === 'ACCEPTED'
      const canCancelReject = options.canDecide && item.status === 'REJECTED'
      return h(ActionCell, {
        viewLabel: 'Lihat detail',
        manageLabel: options.canDecide && isWaiting ? 'Terima' : undefined,
        editLabel:
          options.canDecide && isWaiting
            ? 'Tolak'
            : canCancelAccept
              ? 'Batalkan penerimaan'
              : canCancelReject
                ? 'Batalkan penolakan'
                : undefined,
        hideEdit: !(
          (options.canDecide && isWaiting) ||
          canCancelAccept ||
          canCancelReject
        ),
        hideDelete: true,
        onView: () => options.onView(item.applicationId),
        onManage: () => options.onAction('accept', item),
        onEdit: () => {
          if (isWaiting) options.onAction('reject', item)
          else if (canCancelAccept) options.onAction('cancel-acceptance', item)
          else if (canCancelReject) options.onAction('cancel-rejection', item)
        },
      })
    },
  }

  return [...selectCol, ...baseCols, ...middleCols, actionCol]
}
