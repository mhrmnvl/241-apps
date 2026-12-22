<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { packMetaFormSchema } from '../schemas/pack-form-schemas'
import type { PackMetaFormValues } from '../schemas/pack-form-schemas'

const props = defineProps<{
  open: boolean
  mode: 'create' | 'edit'
  initial?: PackMetaFormValues
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: PackMetaFormValues]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: packMetaFormSchema,
  initialValues: { title: '', subject: '', description: '' },
})

watch(
  () => [props.open, props.initial] as const,
  ([isOpen, initial]) => {
    if (!isOpen) return
    resetForm({
      values: {
        title: initial?.title ?? '',
        subject: initial?.subject ?? '',
        description: initial?.description ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', {
    title: values.title.trim(),
    subject: values.subject.trim(),
    description: values.description.trim(),
  })
  emit('update:open', false)
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="mode === 'create' ? 'Buat Paket Soal Baru' : 'Ubah Info Paket'"
    description="Paket soal dapat dipakai di Kotak Bernomor dan mode game lainnya."
    submit-label="Simpan"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="title"
      label="Judul Paket Soal"
      required
    >
      <FormControl>
        <Input v-bind="componentField" />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="subject"
      label="Mata Pelajaran (opsional)"
    >
      <FormControl>
        <Input v-bind="componentField" />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="description"
      label="Deskripsi Singkat (opsional)"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
