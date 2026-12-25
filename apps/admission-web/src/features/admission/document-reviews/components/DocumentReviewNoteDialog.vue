<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'

const props = defineProps<{
  open: boolean
  title: string
  description: string
  label: string
  requiredMessage: string
  maxLength: number
  rows: number
  submitLabel: string
  submittingLabel: string
  formTestId: string
  destructive?: boolean
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [text: string]
}>()

const schema = z.object({
  text: z
    .string()
    .trim()
    .superRefine((val, ctx) => {
      if (!val) {
        ctx.addIssue({ code: 'custom', message: props.requiredMessage })
      } else if (val.length > props.maxLength) {
        ctx.addIssue({
          code: 'custom',
          message: `Maksimal ${props.maxLength} karakter.`,
        })
      }
    }),
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { text: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { text: '' } })
  },
)

const onSubmit = handleSubmit((parsed) => {
  emit('confirm', parsed.text)
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="title"
    :description="description"
    :submit-label="submitLabel"
    :submitting-label="submittingLabel"
    :submitting="acting"
    :destructive="destructive"
    :data-test="formTestId"
    @update:open="(next) => !next && emit('close')"
    @submit="onSubmit"
  >
    <AdmissionField
      v-slot="{ componentField }"
      name="text"
      :label="label"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          :rows="rows"
          :maxlength="maxLength"
          :disabled="acting"
        />
      </FormControl>
    </AdmissionField>
  </FormDialog>
</template>
