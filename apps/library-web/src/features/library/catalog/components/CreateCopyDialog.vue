<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { createCopyFormSchema } from '../schemas/catalogSchemas'
import type {
  AcquisitionSource,
  CopyCondition,
  CreateCopyInput,
} from '../types'
import CreateCopyFields from './CreateCopyFields.vue'

const props = defineProps<{
  open: boolean
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateCopyInput]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: createCopyFormSchema,
  initialValues: {
    copyCode: '',
    condition: 'GOOD' as CopyCondition,
    acquisitionSource: 'BOS' as AcquisitionSource,
    acquiredAt: '',
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        copyCode: '',
        condition: 'GOOD',
        acquisitionSource: 'BOS',
        acquiredAt: '',
        notes: '',
      },
    })
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', {
    copyCode: form.copyCode.trim(),
    condition: form.condition,
    acquisitionSource: form.acquisitionSource,
    acquiredAt: form.acquiredAt.trim() || null,
    notes: form.notes.trim() || null,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Eksemplar Buku"
    description="Catat kode inventaris, kondisi fisik, dan sumber perolehan eksemplar."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <CreateCopyFields :disabled="submitting" />
  </FormDialog>
</template>
