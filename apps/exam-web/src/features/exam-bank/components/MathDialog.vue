<script setup lang="ts">
import { useId, watch } from 'vue'
import * as z from 'zod'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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

const formId = useId()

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
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>{{
          editing ? 'Ubah Rumus' : 'Sisipkan Rumus'
        }}</DialogTitle>
        <DialogDescription>
          Tulis rumus dalam LaTeX, misalnya \frac{1}{2}.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          :id="formId"
          class="space-y-3"
          @submit.prevent="confirm"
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
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          variant="outline"
          type="button"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
        >
          {{ editing ? 'Simpan' : 'Sisipkan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
