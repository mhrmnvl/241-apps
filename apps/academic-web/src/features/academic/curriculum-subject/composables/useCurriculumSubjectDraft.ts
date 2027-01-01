import { computed, reactive, ref } from 'vue'
import type { Ref } from 'vue'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { curriculumSubjectFieldSchemas } from '../schemas/curriculumSubjectSchema'
import type {
  BulkUpdateCurriculumSubjectsResult,
  CurriculumSubject,
  CurriculumSubjectChange,
  CurriculumSubjectField,
} from '../types'

interface CellDraft {
  input: string
  value?: number
  error?: string | undefined
}
type RowDraft = Partial<Record<CurriculumSubjectField, CellDraft>>
const fields = ['hoursPerWeek', 'passingScore'] as const

export function useCurriculumSubjectDraft(
  items: Ref<CurriculumSubject[]>,
  persist: (
    items: CurriculumSubjectChange[],
  ) => Promise<BulkUpdateCurriculumSubjectsResult>,
) {
  const drafts = reactive(new Map<string, RowDraft>())
  const saved = computed(
    () => new Map(items.value.map((item) => [item.id, item])),
  )
  const error = ref<string | null>(null)
  const isSaving = ref(false)
  const pending = computed(() => {
    const rows = new Map<string, CurriculumSubjectChange>()
    let invalid = false
    for (const [id, draft] of drafts) {
      const previous = saved.value.get(id)
      const change: CurriculumSubjectChange = { id }
      let changed = false
      for (const field of fields) {
        const cell = draft[field]
        if (
          !cell ||
          (cell.value !== undefined && cell.value === previous?.[field])
        )
          continue
        changed = true
        if (cell.value === undefined) invalid = true
        else change[field] = cell.value
      }
      if (changed) rows.set(id, change)
    }
    return { rows, invalid }
  })

  function edit(
    item: CurriculumSubject,
    field: CurriculumSubjectField,
    input: string,
  ) {
    if (isSaving.value) return
    error.value = null
    const row = { ...drafts.get(item.id) }
    const parsed = curriculumSubjectFieldSchemas[field].safeParse(input)
    if (!parsed.success)
      row[field] = { input, error: parsed.error.issues[0]?.message }
    else if (parsed.data === item[field]) delete row[field]
    else row[field] = { input, value: parsed.data }

    if (row.hoursPerWeek || row.passingScore) drafts.set(item.id, row)
    else drafts.delete(item.id)
  }

  function cancel() {
    drafts.clear()
    error.value = null
  }

  async function save() {
    const { rows, invalid } = pending.value
    if (isSaving.value || invalid || rows.size === 0) return
    isSaving.value = true
    error.value = null
    try {
      await persist([...rows.values()])
      cancel()
    } catch (cause: unknown) {
      error.value = readServiceError(
        cause,
        'Gagal menyimpan mata pelajaran kurikulum.',
      )
    } finally {
      isSaving.value = false
    }
  }

  return { drafts, pending, isSaving, error, edit, cancel, save }
}
