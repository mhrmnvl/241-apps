<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { tagFormSchema } from '../schemas/taxonomySchemas'
import type { CreateTagInput, PostTag, UpdateTagInput } from '../types'

const props = defineProps<{
  open: boolean
  editing: PostTag | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateTagInput]
  update: [payload: { id: string; data: UpdateTagInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: tagFormSchema,
  initialValues: { name: '' },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: { name: editing?.name ?? '' },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const payload = { name: form.name.trim() }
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
    :title="editing ? 'Ubah Tag' : 'Tambah Tag'"
    description="Tag digunakan untuk mengelompokkan berita, artikel, dan pengumuman."
    submit-label="Simpan"
    submitting-label="Menyimpan…"
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Tag"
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
