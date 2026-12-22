<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { revokeCredentialTypedSchema } from '../schemas/credentialSchema'
import type { Credential } from '../types'

const props = defineProps<{
  open: boolean
  credential: Credential | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [payload: { id: string; reason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: revokeCredentialTypedSchema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { reason: '' } })
  },
)

const onSubmit = handleSubmit((values) => {
  if (!props.credential) return
  emit('confirm', { id: props.credential.id, reason: values.reason })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Cabut Kartu Presensi"
    :description="`Tuliskan alasan pencabutan kartu untuk ${credential?.holder.displayName ?? credential?.holder.username ?? '-'}.`"
    submit-label="Cabut Kartu"
    :submitting="isSaving"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan Pencabutan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          placeholder="Mis. kartu hilang atau rusak"
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
