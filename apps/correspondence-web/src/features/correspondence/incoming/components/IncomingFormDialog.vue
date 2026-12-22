<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { ref, watch } from 'vue'
import { toast } from 'vue-sonner'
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
import { useForm } from '@mts241alikhlash/ui/form'
import { dateInputOrToday } from '@/features/correspondence/outgoing/utils/hijriDate'
import { extractFirstFile } from '@/shared/api/imageUpload'
import {
  type IncomingLetterFormValues,
  incomingLetterFormSchema,
  validateArchiveUpload,
} from '../schemas/incomingSchemas'
import type {
  CreateIncomingLetterPayload,
  IncomingLetter,
  UpdateIncomingLetterPayload,
} from '../types'
import IncomingFormFields from './IncomingFormFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    editing: IncomingLetter | null
    submitting?: boolean
    errorMessage?: string | null
    canUploadFile?: boolean
  }>(),
  {
    submitting: false,
    errorMessage: null,
    canUploadFile: true,
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: { data: CreateIncomingLetterPayload; file: File | null }]
  update: [
    payload: {
      id: string
      data: UpdateIncomingLetterPayload
      file: File | null
    },
  ]
}>()

const selectedFile = ref<File | null>(null)

function buildFormValues(
  letter: IncomingLetter | null,
): IncomingLetterFormValues {
  return {
    originLetterNumber: letter?.originLetterNumber ?? '',
    senderName: letter?.senderName ?? '',
    letterDate: letter ? dateInputOrToday(letter.letterDate) : todayWib(),
    receivedDate: letter ? dateInputOrToday(letter.receivedDate) : todayWib(),
    subject: letter?.subject ?? '',
    urgency: letter?.urgency ?? 'NORMAL',
    summary: letter?.summary ?? '',
  }
}

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: incomingLetterFormSchema,
  initialValues: buildFormValues(props.editing),
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    selectedFile.value = null
    resetForm({ values: buildFormValues(props.editing) })
  },
  { immediate: true },
)

watch(
  () => props.editing?.id ?? null,
  (nextId, prevId) => {
    if (!props.open) return
    if (prevId === null && nextId !== null) return
    selectedFile.value = null
    resetForm({ values: buildFormValues(props.editing) })
  },
)

function handleFileSelect(event: Event): void {
  const file = extractFirstFile(event)
  if (!file) return
  const validationError = validateArchiveUpload(file)
  if (validationError) {
    toast.error(validationError)
    return
  }
  selectedFile.value = file
}

const onSubmit = handleSubmit((form) => {
  const payload = {
    originLetterNumber: form.originLetterNumber.trim(),
    senderName: form.senderName.trim(),
    letterDate: form.letterDate,
    receivedDate: form.receivedDate,
    subject: form.subject.trim(),
    urgency: form.urgency,
    summary: form.summary.trim() || null,
  }
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: payload,
      file: selectedFile.value,
    })
    return
  }
  emit('create', {
    data: payload,
    file: selectedFile.value,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="incoming-form-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Surat Masuk' : 'Catat Surat Masuk' }}
        </DialogTitle>
        <DialogDescription>
          Catat identitas surat masuk dan berkas scan opsional tanpa wajib
          mengisi disposisi terlebih dahulu.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="grid gap-4 sm:grid-cols-2">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
            class="sm:col-span-2"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <IncomingFormFields
            :letter-date="values.letterDate"
            :received-date="values.receivedDate"
            :existing-file-name="editing?.fileOriginalName ?? null"
            :selected-file-name="selectedFile?.name ?? null"
            :can-upload-file="canUploadFile"
            :disabled="submitting"
            @update:letter-date="setFieldValue('letterDate', $event)"
            @update:received-date="setFieldValue('receivedDate', $event)"
            @update:urgency="setFieldValue('urgency', $event)"
            @file-select="handleFileSelect"
            @file-clear="selectedFile = null"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
