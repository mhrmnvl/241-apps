import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { Incident } from '../types'

export interface IncidentActionHandlers {
  canUpdate: boolean
  canDelete: boolean
  onView: (incident: Incident) => void
  onEdit: (incident: Incident) => void
  onDelete: (incident: Incident) => Promise<boolean>
  onPrintSlip: (incident: Incident) => void
}

export function renderIncidentActions(
  row: Incident,
  handlers: IncidentActionHandlers,
) {
  const printBtn =
    row.kind === 'TARDINESS'
      ? h(
          Button,
          {
            type: 'button',
            variant: 'outline',
            size: 'sm',
            onClick: (event: Event) => {
              event.stopPropagation()
              handlers.onPrintSlip(row)
            },
          },
          () => [
            h(Printer, { class: 'size-3.5', 'aria-hidden': 'true' }),
            'Cetak Slip Masuk',
          ],
        )
      : null

  const actionMenu =
    handlers.canUpdate || handlers.canDelete
      ? h(ActionCell, {
          viewLabel: 'Detail',
          editLabel: 'Ubah',
          deleteLabel: 'Hapus',
          hideEdit: !handlers.canUpdate,
          hideDelete: !handlers.canDelete,
          deleteTitle: `Hapus catatan ${row.kind === 'TARDINESS' ? 'kesiangan' : 'pelanggaran'}?`,
          deleteDescription: `Catatan untuk ${row.studentNameSnapshot} akan dihapus dari daftar aktif.`,
          onView: () => handlers.onView(row),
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
    printBtn,
    actionMenu,
  ])
}
