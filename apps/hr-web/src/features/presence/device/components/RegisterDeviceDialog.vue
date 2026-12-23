<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { registerDeviceTypedSchema } from '../schemas/deviceSchema'
import type { CreateDeviceInput } from '../types'

const props = defineProps<{
  open: boolean
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateDeviceInput]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: registerDeviceTypedSchema,
  initialValues: { name: '', location: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) resetForm()
  },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', {
    name: values.name,
    location: values.location || undefined,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Daftarkan Perangkat Gerbang"
    description="Tambahkan perangkat gerbang baru untuk menghasilkan token pairing kiosk."
    submit-label="Simpan"
    :submitting="isSaving"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Gerbang"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="location"
      label="Lokasi"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
