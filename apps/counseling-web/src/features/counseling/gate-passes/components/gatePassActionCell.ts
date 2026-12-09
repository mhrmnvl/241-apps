import { h } from 'vue'
import { Ban, CheckCircle2, Printer } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { GatePass } from '../types'

export interface GatePassActionHandlers {
  canManage: boolean
  onMarkReturned: (row: GatePass) => void
  onPrintSlip: (row: GatePass) => void
  onEdit: (row: GatePass) => void
  onCancel: (row: GatePass) => void
  onDelete: (row: GatePass) => Promise<boolean>
}

export function renderGatePassActions(
  row: GatePass,
  handlers: GatePassActionHandlers,
) {
  const returnBtn =
    handlers.canManage && row.status === 'OUT'
      ? h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            'data-testid': 'mark-returned-button',
            onClick: (event: Event) => {
              event.stopPropagation()
              handlers.onMarkReturned(row)
            },
          },
          () => [
            h(CheckCircle2, { class: 'size-3.5', 'aria-hidden': 'true' }),
            'Tandai Kembali',
          ],
        )
      : null

  const printBtn = h(
    Button,
    {
      type: 'button',
      variant: 'outline',
      size: 'sm',
      'data-testid': 'print-gate-pass-slip-button',
      onClick: (event: Event) => {
        event.stopPropagation()
        handlers.onPrintSlip(row)
      },
    },
    () => [
      h(Printer, { class: 'size-3.5', 'aria-hidden': 'true' }),
      'Cetak Slip',
    ],
  )

  const canCancelRow =
    handlers.canManage && (row.status === 'OUT' || row.status === 'COMPLETED')

  const actionMenu = handlers.canManage
    ? h(ActionCell, {
        editLabel: 'Ubah',
        deleteLabel: 'Hapus',
        hideEdit: false,
        hideDelete: false,
        items: canCancelRow
          ? [
              {
                label: 'Batalkan Izin',
                icon: Ban,
                destructive: true,
                onClick: () => handlers.onCancel(row),
              },
            ]
          : undefined,
        deleteTitle: `Hapus izin "${row.passNumber}"?`,
        deleteDescription: `Catatan izin keluar-masuk untuk ${row.studentNameSnapshot} akan dihapus dari daftar aktif.`,
        onEdit: () => handlers.onEdit(row),
        onDelete: async ({
          closeAlert,
          setLoading,
        }: {
          closeAlert: () => void
          setLoading: (state: boolean) => void
        }) => {
          setLoading(true)
          try {
            await handlers.onDelete(row)
            setLoading(false)
            closeAlert()
          } catch {
            setLoading(false)
          }
        },
      })
    : null

  return h('div', { class: 'flex items-center justify-center gap-2' }, [
    returnBtn,
    printBtn,
    actionMenu,
  ])
}
