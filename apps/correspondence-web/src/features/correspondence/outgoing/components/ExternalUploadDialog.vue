<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { useForm } from '@mts241alikhlash/ui/form'
import type { LetterCategoryWithSequence } from '@/features/correspondence/templates/types'
import { extractFirstFile } from '@/shared/api/imageUpload'
import {
  externalUploadSchema,
  validateArchiveUpload,
} from '../schemas/outgoingSchemas'
import type { CreateOutgoingLetterPayload } from '../types'
import ExternalUploadFields from './ExternalUploadFields.vue'

const props = defineProps<{
  open: boolean
  categories: LetterCategoryWithSequence[]
  defaultCity: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [
    payload: {
      data: CreateOutgoingLetterPayload
      archiveFile: File | null
    },
  ]
}>()

const selectedFile = ref<File | null>(null)
const activeCategories = computed(() =>
  props.categories.filter((cat) => cat.isActive),
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: externalUploadSchema,
  initialValues: {
    categoryId: '',
    letterDate: todayWib(),
    city: props.defaultCity || 'Bandung',
    subject: '',
    recipientSummary: '',
    notes: '',
    issueImmediately: true,
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    selectedFile.value = null
    resetForm({
      values: {
        categoryId: activeCategories.value[0]?.id ?? '',
        letterDate: todayWib(),
        city: props.defaultCity || 'Bandung',
        subject: '',
        recipientSummary: '',
        notes: '',
        issueImmediately: true,
      },
    })
  },
  { immediate: true },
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
  emit('submit', {
    data: {
      categoryId: form.categoryId,
      mode: 'EXTERNAL_UPLOAD',
      layoutType: 'FORMAL_LETTER',
      letterDate: form.letterDate,
      city: form.city.trim(),
      subject: form.subject.trim(),
      recipientSummary: form.recipientSummary.trim() || null,
      attachmentLabel: '-',
      showRecipientBlock: false,
      showBasmalah: false,
      showHijriDate: true,
      showClosingMotto: false,
      hasAppendix: false,
      useDigitalSignature: false,
      useDigitalStamp: false,
      notes: form.notes.trim() || null,
      issueImmediately: form.issueImmediately,
    },
    archiveFile: selectedFile.value,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Arsip Surat Keluar Eksternal"
    description="Catat surat keluar yang dibuat di luar aplikasi beserta berkas scan PDF atau gambar arsipnya."
    size="xl"
    two-columns
    data-testid="external-upload-dialog"
    submit-label="Simpan Arsip"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
      class="sm:col-span-2"
    >
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>

    <ExternalUploadFields
      :active-categories="activeCategories"
      :letter-date="values.letterDate"
      :issue-immediately="values.issueImmediately"
      :selected-file-name="selectedFile?.name ?? null"
      :disabled="submitting"
      @update:category-id="setFieldValue('categoryId', $event)"
      @update:letter-date="setFieldValue('letterDate', $event)"
      @update:issue-immediately="setFieldValue('issueImmediately', $event)"
      @file-select="handleFileSelect"
      @file-clear="selectedFile = null"
    />
  </FormDialog>
</template>
