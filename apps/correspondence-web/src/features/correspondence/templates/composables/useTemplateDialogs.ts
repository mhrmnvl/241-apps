import { ref } from 'vue'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import type {
  CreateCategoryPayload,
  CreateTemplatePayload,
  LetterCategoryWithSequence,
  LetterTemplate,
  SetCategorySequencePayload,
  UpdateCategoryPayload,
  UpdateTemplatePayload,
} from '../types'

export interface TemplateDialogMutations {
  createCategory: (payload: CreateCategoryPayload) => Promise<void>
  updateCategory: (input: {
    id: string
    payload: UpdateCategoryPayload
  }) => Promise<void>
  setCategorySequence: (input: {
    id: string
    payload: SetCategorySequencePayload
  }) => Promise<void>
  createTemplate: (payload: CreateTemplatePayload) => Promise<void>
  updateTemplate: (input: {
    id: string
    payload: UpdateTemplatePayload
  }) => Promise<void>
  duplicateTemplate: (id: string) => void
}

export function useTemplateDialogs(mutations: TemplateDialogMutations) {
  const categoryDialogOpen = ref(false)
  const editingCategory = ref<LetterCategoryWithSequence | null>(null)
  const categoryError = ref<string | null>(null)

  const sequenceDialogOpen = ref(false)
  const sequenceCategory = ref<LetterCategoryWithSequence | null>(null)
  const sequenceError = ref<string | null>(null)

  const templateDialogOpen = ref(false)
  const editingTemplate = ref<LetterTemplate | null>(null)
  const templateError = ref<string | null>(null)

  function openCreateCategory(): void {
    editingCategory.value = null
    categoryError.value = null
    categoryDialogOpen.value = true
  }

  function openEditCategory(category: LetterCategoryWithSequence): void {
    editingCategory.value = category
    categoryError.value = null
    categoryDialogOpen.value = true
  }

  function openSequenceDialog(category: LetterCategoryWithSequence): void {
    sequenceCategory.value = category
    sequenceError.value = null
    sequenceDialogOpen.value = true
  }

  async function handleCreateCategory(
    payload: CreateCategoryPayload,
  ): Promise<void> {
    categoryError.value = null
    try {
      await mutations.createCategory(payload)
      categoryDialogOpen.value = false
    } catch (error: unknown) {
      categoryError.value = extractCorrespondenceError(
        error,
        'Gagal menambahkan kategori surat.',
      )
    }
  }

  async function handleUpdateCategory(payload: {
    id: string
    data: UpdateCategoryPayload
  }): Promise<void> {
    categoryError.value = null
    try {
      await mutations.updateCategory({ id: payload.id, payload: payload.data })
      categoryDialogOpen.value = false
    } catch (error: unknown) {
      categoryError.value = extractCorrespondenceError(
        error,
        'Gagal memperbarui kategori surat.',
      )
    }
  }

  async function handleSetSequence(payload: {
    categoryId: string
    year: number
    lastNumber: number
  }): Promise<void> {
    sequenceError.value = null
    try {
      await mutations.setCategorySequence({
        id: payload.categoryId,
        payload: { year: payload.year, lastNumber: payload.lastNumber },
      })
      sequenceDialogOpen.value = false
    } catch (error: unknown) {
      sequenceError.value = extractCorrespondenceError(
        error,
        'Gagal memperbarui nomor urut kategori.',
        {
          conflictFallback:
            'Nomor urut tidak boleh lebih kecil dari nomor surat yang sudah terbit atau terjadi konflik.',
        },
      )
    }
  }

  function openCreateTemplate(): void {
    editingTemplate.value = null
    templateError.value = null
    templateDialogOpen.value = true
  }

  function openEditTemplate(template: LetterTemplate): void {
    editingTemplate.value = template
    templateError.value = null
    templateDialogOpen.value = true
  }

  async function handleCreateTemplate(
    payload: CreateTemplatePayload,
  ): Promise<void> {
    templateError.value = null
    try {
      await mutations.createTemplate(payload)
      templateDialogOpen.value = false
    } catch (error: unknown) {
      templateError.value = extractCorrespondenceError(
        error,
        'Gagal menambahkan template surat.',
      )
    }
  }

  async function handleUpdateTemplate(payload: {
    id: string
    data: UpdateTemplatePayload
  }): Promise<void> {
    templateError.value = null
    try {
      await mutations.updateTemplate({ id: payload.id, payload: payload.data })
      templateDialogOpen.value = false
    } catch (error: unknown) {
      templateError.value = extractCorrespondenceError(
        error,
        'Gagal memperbarui template surat.',
      )
    }
  }

  function handleDuplicateTemplate(template: LetterTemplate): void {
    mutations.duplicateTemplate(template.id)
  }

  return {
    categoryDialogOpen,
    editingCategory,
    categoryError,
    sequenceDialogOpen,
    sequenceCategory,
    sequenceError,
    templateDialogOpen,
    editingTemplate,
    templateError,
    openCreateCategory,
    openEditCategory,
    openSequenceDialog,
    handleCreateCategory,
    handleUpdateCategory,
    handleSetSequence,
    openCreateTemplate,
    openEditTemplate,
    handleCreateTemplate,
    handleUpdateTemplate,
    handleDuplicateTemplate,
  }
}
