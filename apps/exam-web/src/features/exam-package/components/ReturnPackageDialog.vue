<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import * as z from 'zod'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'

const props = defineProps<{
  open: boolean
  noteCount: number
  busy: boolean
  error: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [note: string]
}>()

const schema = toTypedSchema(
  z.object({
    note: z
      .string()
      .trim()
      .min(1, 'Catatan untuk guru wajib diisi')
      .max(1000, 'Catatan maksimal 1000 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { note: '' },
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { note: '' } })
  },
)

const submit = handleSubmit((values) => {
  if (props.busy) return
  emit('confirm', values.note)
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Kembalikan Paket"
    description="Tulis catatan untuk guru, lalu kembalikan paket."
    submit-label="Kembalikan"
    submitting-label="Mengembalikan..."
    :submitting="busy"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="note"
      label="Catatan untuk Guru"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          maxlength="1000"
          rows="4"
        />
      </FormControl>
    </FloatingField>
    <p class="text-control text-muted-foreground">
      {{
        noteCount > 0
          ? `${noteCount} soal sudah diberi catatan.`
          : 'Belum ada catatan pada soal.'
      }}
    </p>
  </FormDialog>
</template>
