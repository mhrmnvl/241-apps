<script setup lang="ts">
import { ref, useId, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import * as z from 'zod'
import { FormattedNumberInput } from '@mts241alikhlash/ui'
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

const props = defineProps<{
  open: boolean
  roomId: string
  roomName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  extended: []
}>()

const formId = useId()
const error = ref<string | null>(null)
const busy = ref(false)

const schema = toTypedSchema(
  z.object({
    minutes: z
      .number({ error: 'Tambahan menit wajib diisi' })
      .int('Tambahan menit harus bilangan bulat')
      .min(1, 'Tambahan menit minimal 1')
      .max(120, 'Tambahan menit maksimal 120'),
    reason: z
      .string()
      .trim()
      .min(5, 'Alasan minimal 5 karakter')
      .max(300, 'Alasan maksimal 300 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { minutes: 10, reason: '' },
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { minutes: 10, reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  if (busy.value) return
  busy.value = true
  error.value = null
  const done = await examEventService.extendRoomTime(
    props.roomId,
    values.minutes,
    values.reason,
  )
  busy.value = false
  if (done) {
    resetForm({ values: { minutes: 10, reason: '' } })
    emit('extended')
    emit('update:open', false)
  } else {
    error.value = 'Gagal menambah waktu ruangan.'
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
        <DialogTitle>Tambah Waktu Ruangan</DialogTitle>
        <DialogDescription>
          {{ roomName }} · Penambahan waktu berlaku untuk seluruh peserta aktif
          di ruangan ini.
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
            v-slot="{ value, handleChange }"
            name="minutes"
            label="Tambahan Menit"
            required
          >
            <FormControl>
              <FormattedNumberInput
                :model-value="typeof value === 'number' ? value : null"
                numeric
                suffix=" menit"
                :max-digits="3"
                @update:model-value="handleChange"
              />
            </FormControl>
          </FloatingField>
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
          {{ busy ? 'Menyimpan…' : 'Tambah Waktu' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
