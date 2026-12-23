<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { useForm } from '@mts241alikhlash/ui/form'
import { categoryFormSchema } from '../schemas/templatesSchemas'
import type {
  CreateCategoryPayload,
  LetterCategoryWithSequence,
  LetterLayoutType,
  UpdateCategoryPayload,
} from '../types'
import CategoryFormFields from './CategoryFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: LetterCategoryWithSequence | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCategoryPayload]
  update: [payload: { id: string; data: UpdateCategoryPayload }]
}>()

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: categoryFormSchema,
  initialValues: {
    code: '',
    name: '',
    defaultLayout: 'FORMAL_LETTER' as LetterLayoutType,
    numberPattern: '',
    sequencePadding: 3,
    sortOrder: 0,
    description: '',
    isActive: true,
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    resetForm({
      values: {
        code: editing?.code ?? '',
        name: editing?.name ?? '',
        defaultLayout: editing?.defaultLayout ?? 'FORMAL_LETTER',
        numberPattern: editing?.numberPattern ?? '',
        sequencePadding: editing?.sequencePadding ?? 3,
        sortOrder: editing?.sortOrder ?? 0,
        description: editing?.description ?? '',
        isActive: editing?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const payload = {
    code: form.code.trim(),
    name: form.name.trim(),
    defaultLayout: form.defaultLayout,
    numberPattern: form.numberPattern.trim() || null,
    sequencePadding: form.sequencePadding,
    sortOrder: form.sortOrder,
    description: form.description.trim() || null,
    isActive: form.isActive,
  }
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
    :title="editing ? 'Ubah Kategori Surat' : 'Tambah Kategori Surat'"
    description="Atur kode klasifikasi, tata letak bawaan, pola penomoran, dan status aktif kategori surat."
    size="xl"
    two-columns
    data-testid="category-form-dialog"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
      class="sm:col-span-2"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <CategoryFormFields
      :is-active="values.isActive"
      :disabled="submitting"
      @update:is-active="setFieldValue('isActive', $event)"
    />
  </FormDialog>
</template>
