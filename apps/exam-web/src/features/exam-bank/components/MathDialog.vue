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
import MathPreview from './MathPreview.vue'

const props = defineProps<{ initial: string; editing: boolean }>()
const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [latex: string] }>()

const schema = toTypedSchema(
  z.object({
    latex: z.string().trim().min(1, 'Rumus wajib diisi'),
  }),
)

const { handleSubmit, values, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { latex: props.initial },
})

watch(
  () => [open.value, props.initial] as const,
  ([isOpen, initial]) => {
    if (isOpen) resetForm({ values: { latex: initial } })
  },
  { immediate: true },
)

const confirm = handleSubmit((form) => {
  emit('confirm', form.latex)
  open.value = false
})
</script>

<template>
  <FormDialog
    v-model:open="open"
    :title="editing ? 'Ubah Rumus' : 'Sisipkan Rumus'"
    description="Tulis rumus dalam LaTeX, misalnya \frac{1}{2}."
    :submit-label="editing ? 'Simpan' : 'Sisipkan'"
    @submit="confirm"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="latex"
      label="Rumus (LaTeX)"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          class="resize-none"
          dir="ltr"
        />
      </FormControl>
    </FloatingField>
    <MathPreview :latex="values.latex" />
  </FormDialog>
</template>
