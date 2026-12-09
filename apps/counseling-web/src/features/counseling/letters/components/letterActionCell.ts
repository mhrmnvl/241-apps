import { h } from 'vue'
import { Printer } from '@lucide/vue'
import { ActionCell } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import type { LetterSummary } from '../types'

export interface LetterActionHandlers {
  canUpdate: boolean
  canDelete: boolean
  onView: (letter: LetterSummary) => void
  onEdit: (letter: LetterSummary) => void
  onPrint: (letter: LetterSummary) => void
  onDelete: (letter: LetterSummary) => Promise<boolean>
}

export function renderLetterActions(
  row: LetterSummary,
  handlers: LetterActionHandlers,
) {
  const isDraft = row.status === 'DRAFT'
  const canEditDraft = isDraft && handlers.canUpdate
  const canDeleteDraft = isDraft && handlers.canDelete

  const printBtn = h(
    Button,
    {
      type: 'button',
      variant: 'outline',
      size: 'sm',
      onClick: (event: Event) => {
        event.stopPropagation()
        handlers.onPrint(row)
      },
    },
    () => [h(Printer, { class: 'size-3.5', 'aria-hidden': 'true' }), 'Cetak'],
  )

  const actionMenu = h(ActionCell, {
    viewLabel: 'Detail',
    editLabel: 'Ubah Draf',
    deleteLabel: 'Hapus Draf',
    hideEdit: !canEditDraft,
    hideDelete: !canDeleteDraft,
    deleteTitle: 'Hapus draf surat?',
    deleteDescription: `Draf "${row.subject}" akan dihapus permanen.`,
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

  return h('div', { class: 'flex items-center justify-center gap-2' }, [
    printBtn,
    actionMenu,
  ])
}
