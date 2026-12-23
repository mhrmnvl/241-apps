<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  titleFormSchema,
  toCreateTitleInput,
  toUpdateTitleInput,
} from '../schemas/catalogSchemas'
import type {
  BookCategory,
  BookTitle,
  CreateTitleInput,
  UpdateTitleInput,
} from '../types'
import TitleFormFields from './TitleFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: BookTitle | null
  categories: readonly BookCategory[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateTitleInput]
  update: [payload: { id: string; data: UpdateTitleInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: titleFormSchema,
  initialValues: {
    categoryId: '',
    title: '',
    author: '',
    publisher: '',
    publishYear: null as number | null,
    isbn: '',
    ddcCode: '',
    shelfLocation: '',
    language: 'id',
    description: '',
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        categoryId: editing?.categoryId ?? '',
        title: editing?.title ?? '',
        author: editing?.author ?? '',
        publisher: editing?.publisher ?? '',
        publishYear: editing?.publishYear ?? null,
        isbn: editing?.isbn ?? '',
        ddcCode: editing?.ddcCode ?? '',
        shelfLocation: editing?.shelfLocation ?? '',
        language: editing?.language ?? 'id',
        description: editing?.description ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', { id: props.editing.id, data: toUpdateTitleInput(form) })
    return
  }
  emit('create', toCreateTitleInput(form))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Judul Buku' : 'Tambah Judul Buku'"
    description="Kelola informasi bibliografi judul buku koleksi perpustakaan."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <TitleFormFields
      :categories="categories"
      :disabled="submitting"
    />
  </FormDialog>
</template>
