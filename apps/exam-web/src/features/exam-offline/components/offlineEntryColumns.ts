import { h } from 'vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Input } from '@mts241alikhlash/ui/input'
import type { RowDraft, RowState } from '../composables/useOfflineScoreEntry'
import {
  PUBLICATION_LABELS,
  SCORE_STATUS_LABELS,
  type OfflineRosterRow,
} from '../types'

export interface EntryColumnOptions {
  drafts: Record<string, RowDraft>
  rowStates: Record<string, RowState>
  canWrite: boolean
  onScore: (studentId: string, text: string) => void
  onNote: (studentId: string, text: string) => void
  onCommit: (studentId: string) => void
  onScoreKeydown: (studentId: string, event: KeyboardEvent) => void
  onPaste: (studentId: string, event: ClipboardEvent) => void
}

const SAVE_LABELS: Partial<Record<RowState['status'], string>> = {
  saving: 'Menyimpan…',
  saved: 'Tersimpan',
  error: 'Gagal disimpan',
}

const nameText = (row: OfflineRosterRow) => row.name ?? 'Siswa tidak ditemukan'
const numberText = (row: OfflineRosterRow) => row.participantNumber ?? '-'
const absent = (row: OfflineRosterRow) => row.status === 'ABSENT'
const muted = (row: OfflineRosterRow, text: string) =>
  h('span', { class: absent(row) ? 'text-muted-foreground' : undefined }, text)

export const statusText = (row: OfflineRosterRow) =>
  row.publication == null
    ? SCORE_STATUS_LABELS[row.status]
    : `${SCORE_STATUS_LABELS[row.status]} · ${PUBLICATION_LABELS[row.publication]}`

export function buildOfflineEntryColumns(
  options: EntryColumnOptions,
): DataTableColumnDef<OfflineRosterRow>[] {
  const stateOf = (row: OfflineRosterRow) =>
    options.rowStates[row.studentId] ?? { status: 'idle', message: null }
  const draftOf = (row: OfflineRosterRow) =>
    options.drafts[row.studentId] ?? { score: '', note: '' }
  const locked = (row: OfflineRosterRow) => !options.canWrite || absent(row)

  return [
    {
      id: 'participantNumber',
      header: 'No. Peserta',
      meta: {
        align: 'center',
        mobileLabel: 'No. Peserta',
        mobileValue: numberText,
      },
      cell: ({ row }) => muted(row.original, numberText(row.original)),
    },
    {
      id: 'name',
      header: 'Nama',
      meta: { align: 'left', strong: true, mobile: 'title' },
      cell: ({ row }) => muted(row.original, nameText(row.original)),
    },
    {
      id: 'score',
      header: 'Nilai',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const student = row.original
        const state = stateOf(student)
        const flagged = state.status === 'invalid' || state.status === 'error'
        return h('div', { class: 'flex flex-col items-center gap-0.5' }, [
          h(Input, {
            modelValue: draftOf(student).score,
            type: 'text',
            inputmode: 'decimal',
            autocomplete: 'off',
            disabled: locked(student),
            'data-score-input': student.studentId,
            'aria-label': `Nilai ${nameText(student)}`,
            'aria-invalid': state.status === 'invalid' ? 'true' : undefined,
            class: 'h-[var(--control-h-sm,1.5rem)] w-16 text-center',
            'onUpdate:modelValue': (value: string | number) =>
              options.onScore(student.studentId, String(value)),
            onBlur: () => options.onCommit(student.studentId),
            onKeydown: (event: KeyboardEvent) =>
              options.onScoreKeydown(student.studentId, event),
            onPaste: (event: ClipboardEvent) =>
              options.onPaste(student.studentId, event),
          }),
          flagged && state.message
            ? h(
                'p',
                { class: 'whitespace-normal text-control text-destructive' },
                state.message,
              )
            : null,
        ])
      },
    },
    {
      id: 'note',
      header: 'Catatan',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h(Input, {
          modelValue: draftOf(row.original).note,
          type: 'text',
          maxlength: 300,
          autocomplete: 'off',
          disabled: locked(row.original),
          'aria-label': `Catatan ${nameText(row.original)}`,
          class: 'h-[var(--control-h-sm,1.5rem)] min-w-40',
          'onUpdate:modelValue': (value: string | number) =>
            options.onNote(row.original.studentId, String(value)),
          onBlur: () => options.onCommit(row.original.studentId),
          onKeydown: (event: KeyboardEvent) => {
            if (event.key === 'Enter') options.onCommit(row.original.studentId)
          },
        }),
    },
    {
      id: 'status',
      header: 'Status',
      meta: { align: 'center' },
      cell: ({ row }) => {
        const save = SAVE_LABELS[stateOf(row.original).status]
        return h('div', { 'data-test': 'row-status', class: 'flex flex-col' }, [
          muted(row.original, statusText(row.original)),
          save
            ? h(
                'span',
                {
                  class:
                    stateOf(row.original).status === 'error'
                      ? 'text-destructive'
                      : 'text-muted-foreground',
                },
                save,
              )
            : null,
        ])
      },
    },
  ]
}
