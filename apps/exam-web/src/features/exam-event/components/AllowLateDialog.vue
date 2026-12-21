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
import {
  examEventService,
  type SeatedStudent,
} from '../services/examEventService'

const props = defineProps<{
  roomId: string
  target: SeatedStudent | null
}>()

const emit = defineEmits<{
  close: []
  saved: []
}>()

const formId = useId()
const saving = ref(false)
const error = ref<string | null>(null)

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
  () => props.target,
  (target) => {
    if (!target) return
    resetForm({ values: { reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  const row = props.target
  if (!row || saving.value) return
  saving.value = true
  error.value = null
  const result = await examEventService.allowLate(
    props.roomId,
    row.studentId,
    values.reason,
  )
  saving.value = false
  if (result.success) {
    emit('saved')
    emit('close')
  } else {
    error.value = result.error
  }
})
</script>

<template>
  <Dialog
    :open="target !== null"
    @update:open="(value: boolean) => !value && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Izinkan Masuk Terlambat</DialogTitle>
        <DialogDescription>
          {{ target?.name ?? 'Siswa' }} · {{ target?.classroomName ?? '-' }}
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
          :disabled="saving"
          @click="emit('close')"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="saving"
        >
          {{ saving ? 'Menyimpan…' : 'Izinkan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
