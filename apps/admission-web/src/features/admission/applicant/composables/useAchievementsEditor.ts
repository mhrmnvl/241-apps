import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type { Ref } from 'vue'
import { toast } from 'vue-sonner'
import { MAX_DOCUMENT_BYTES } from '@/shared/format'
import { blankAchievement, blankScholarship } from '../domain/formMappers'
import type { AchievementForm, ScholarshipForm } from '../types'

interface EditorState {
  kind: 'achievements' | 'scholarships'
  index: number
  isNew: boolean
  snapshot: AchievementForm | ScholarshipForm | null
}

interface UseAchievementsEditorOptions {
  values: { achievements: AchievementForm[]; scholarships: ScholarshipForm[] }
  achievements: Ref<AchievementForm[]>
  scholarships: Ref<ScholarshipForm[]>
  setValues: (
    partial: Partial<{
      achievements: AchievementForm[]
      scholarships: ScholarshipForm[]
    }>,
    shouldValidate?: boolean,
  ) => void
  validate: () => Promise<{ valid: boolean }>
  uploadAttachment: (file: File) => Promise<{ id: string }>
}

export function useAchievementsEditor(options: UseAchievementsEditorOptions) {
  const editing = ref<EditorState | null>(null)
  const pendingFile = ref<File | null>(null)
  const uploading = ref(false)

  function syncOut(): void {
    options.achievements.value.splice(
      0,
      options.achievements.value.length,
      ...(options.values.achievements ?? []),
    )
    options.scholarships.value.splice(
      0,
      options.scholarships.value.length,
      ...(options.values.scholarships ?? []),
    )
  }

  function updateItem(
    kind: 'achievements' | 'scholarships',
    index: number,
    patch: Partial<AchievementForm & ScholarshipForm>,
  ): void {
    if (kind === 'achievements') {
      const list = [...(options.values.achievements ?? [])]
      const row = list[index]
      if (row) list[index] = { ...row, ...patch }
      options.setValues({ achievements: list }, false)
    } else {
      const list = [...(options.values.scholarships ?? [])]
      const row = list[index]
      if (row) list[index] = { ...row, ...patch }
      options.setValues({ scholarships: list }, false)
    }
  }

  function openNew(kind: 'achievements' | 'scholarships'): void {
    if (kind === 'achievements') {
      const next = [...(options.values.achievements ?? []), blankAchievement()]
      options.setValues({ achievements: next }, false)
      editing.value = {
        kind,
        index: next.length - 1,
        isNew: true,
        snapshot: null,
      }
    } else {
      const next = [...(options.values.scholarships ?? []), blankScholarship()]
      options.setValues({ scholarships: next }, false)
      editing.value = {
        kind,
        index: next.length - 1,
        isNew: true,
        snapshot: null,
      }
    }
    pendingFile.value = null
  }

  function openEdit(
    kind: 'achievements' | 'scholarships',
    index: number,
  ): void {
    const row =
      kind === 'achievements'
        ? options.values.achievements?.[index]
        : options.values.scholarships?.[index]
    if (!row) return
    editing.value = { kind, index, isNew: false, snapshot: { ...row } }
    pendingFile.value = null
  }

  function closeEditor(): void {
    const current = editing.value
    if (!current) return
    if (current.kind === 'achievements') {
      const list = [...(options.values.achievements ?? [])]
      if (current.isNew) list.splice(current.index, 1)
      else if (current.snapshot) {
        list[current.index] = current.snapshot as AchievementForm
      }
      options.setValues({ achievements: list }, false)
    } else {
      const list = [...(options.values.scholarships ?? [])]
      if (current.isNew) list.splice(current.index, 1)
      else if (current.snapshot) {
        list[current.index] = current.snapshot as ScholarshipForm
      }
      options.setValues({ scholarships: list }, false)
    }
    pendingFile.value = null
    editing.value = null
  }

  function onAttach(event: Event): void {
    const input = event.target as HTMLInputElement
    const file = input.files?.[0] ?? null
    if (file && file.size > MAX_DOCUMENT_BYTES) {
      toast.error('Ukuran berkas maksimal 10 MB.')
      input.value = ''
      return
    }
    pendingFile.value = file
  }

  function clearAttachment(): void {
    const current = editing.value
    pendingFile.value = null
    if (!current) return
    updateItem(current.kind, current.index, { fileId: '', fileName: '' })
  }

  async function saveEditor(): Promise<void> {
    const current = editing.value
    if (!current) return
    const result = await options.validate()
    if (!result.valid) return

    if (pendingFile.value) {
      uploading.value = true
      try {
        const uploaded = await options.uploadAttachment(pendingFile.value)
        updateItem(current.kind, current.index, {
          fileId: uploaded.id,
          fileName: pendingFile.value.name,
        })
      } catch (err: unknown) {
        toast.error(readServiceError(err, 'Gagal mengunggah lampiran.'))
        return
      } finally {
        uploading.value = false
      }
    }
    syncOut()
    pendingFile.value = null
    editing.value = null
  }

  function removeRow(
    kind: 'achievements' | 'scholarships',
    index: number,
  ): void {
    if (kind === 'achievements') {
      const list = [...(options.values.achievements ?? [])]
      list.splice(index, 1)
      options.setValues({ achievements: list }, false)
    } else {
      const list = [...(options.values.scholarships ?? [])]
      list.splice(index, 1)
      options.setValues({ scholarships: list }, false)
    }
    syncOut()
  }

  return {
    editing,
    pendingFile,
    uploading,
    openNew,
    openEdit,
    closeEditor,
    onAttach,
    clearAttachment,
    saveEditor,
    removeRow,
  }
}
