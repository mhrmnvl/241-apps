<script setup lang="ts">
import { ref, useId, watch } from 'vue'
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
import { examEventService } from '../services/examEventService'
import type { RoomAccessCode } from '../types'

const props = defineProps<{
  open: boolean
  roomId: string
  roomName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  rotated: [code: RoomAccessCode]
}>()

const formId = useId()
const error = ref<string | null>(null)
const busy = ref(false)

const schema = toTypedSchema(
  z.object({
    reason: z
      .string()
      .trim()
      .min(5, 'Alasan minimal 5 karakter')
      .max(300, 'Alasan maksimal 300 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  if (busy.value) return
  busy.value = true
  error.value = null
  const result = await examEventService.rotateToken(props.roomId, values.reason)
  busy.value = false
  if (result.success) {
    resetForm({ values: { reason: '' } })
    emit('rotated', result.data)
    emit('update:open', false)
  } else {
    error.value = result.error
  }
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Putar Token Ruangan</DialogTitle>
        <DialogDescription>
          {{ roomName }} · Token lama langsung tidak berlaku.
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
            name="reason"
            label="Alasan"
            required
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                maxlength="300"
                rows="3"
              />
            </FormControl>
          </FloatingField>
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
          {{ busy ? 'Memutar…' : 'Putar Token' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
