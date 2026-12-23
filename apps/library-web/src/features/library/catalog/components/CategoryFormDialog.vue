<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { categoryFormSchema } from '../schemas/catalogSchemas'
import type {
  BookCategory,
  CreateCategoryInput,
  UpdateCategoryInput,
} from '../types'

const props = defineProps<{
  open: boolean
  editing: BookCategory | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCategoryInput]
  update: [payload: { id: string; data: UpdateCategoryInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: categoryFormSchema,
  initialValues: { code: '', name: '' },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const payload = { code: form.code.trim(), name: form.name.trim() }
  if (props.editing) {
    emit('update', { id: props.editing.id, data: payload })
    return
  }
  emit('create', payload)
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Kategori Buku' : 'Tambah Kategori Buku'"
    description="Isi kode klasifikasi dan nama kategori buku perpustakaan."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="code"
      label="Kode Kategori"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Kategori"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
