<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { createReferenceTypedSchema } from '../schemas/referenceSchema'
import type { ReferenceCreatePayload, ReferenceRecord } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    editing: ReferenceRecord | null
    singularLabel: string
    codeLabel: string
    codePlaceholder?: string
    codeMaxLength?: number
    nameLabel: string
    namePlaceholder?: string
    submitting: boolean
    errorMessage: string | null
  }>(),
  {
    codePlaceholder: '',
    codeMaxLength: 30,
    namePlaceholder: '',
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: ReferenceCreatePayload]
}>()

const isEdit = computed(() => props.editing !== null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: createReferenceTypedSchema(props.codeMaxLength),
  initialValues: {
    code: '',
    name: '',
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
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  emit('submit', { code: values.code.trim(), name: values.name.trim() })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEdit ? `Ubah ${singularLabel}` : `Tambah ${singularLabel}`"
    :description="`Isi data ${singularLabel.toLowerCase()}.`"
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
      :label="codeLabel"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :maxlength="codeMaxLength"
          :placeholder="codePlaceholder"
          :disabled="submitting || isEdit"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      :label="nameLabel"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="100"
          :placeholder="namePlaceholder"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
