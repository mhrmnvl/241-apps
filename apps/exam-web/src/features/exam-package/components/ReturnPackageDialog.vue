<script setup lang="ts">
import { useId, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import * as z from 'zod'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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

const formId = useId()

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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Kembalikan Paket</DialogTitle>
        <DialogDescription>
          Tulis catatan untuk guru, lalu kembalikan paket.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          :id="formId"
          class="space-y-4"
          @submit.prevent="submit"
        >
          <Alert
            v-if="error"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ error }}</AlertDescription>
          </Alert>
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
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="busy"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="busy"
        >
          {{ busy ? 'Mengembalikan…' : 'Kembalikan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
