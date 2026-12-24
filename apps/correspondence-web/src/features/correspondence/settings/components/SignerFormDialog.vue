<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { useAuthenticatedAsset } from '@mts241alikhlash/web-shared/composables/useAuthenticatedAsset'
import type { EmployeeLookupItem } from '@/features/correspondence/outgoing/types'
import { signerFormSchema } from '../schemas/settingsSchemas'
import { settingsService } from '../services/settingsService'
import type {
  CorrespondenceSigner,
  CreateSignerPayload,
  UpdateSignerPayload,
} from '../types'
import SignerEmployeeField from './SignerEmployeeField.vue'
import SignerFormFields from './SignerFormFields.vue'
import SignerSignatureUpload from './SignerSignatureUpload.vue'

const props = defineProps<{
  open: boolean
  editing: CorrespondenceSigner | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: { data: CreateSignerPayload; signatureFile: File | null }]
  update: [
    payload: {
      id: string
      data: UpdateSignerPayload
      signatureFile: File | null
    },
  ]
}>()

const pendingFile = ref<File | null>(null)
const pendingPreviewUrl = ref<string | null>(null)

function clearPendingFile(): void {
  if (pendingPreviewUrl.value) {
    URL.revokeObjectURL(pendingPreviewUrl.value)
    pendingPreviewUrl.value = null
  }
  pendingFile.value = null
}

onBeforeUnmount(() => {
  clearPendingFile()
})

const existingSignatureAsset = useAuthenticatedAsset(
  () => {
    const signer = props.editing
    if (!signer?.signatureStorageKey) {
      return Promise.resolve(null)
    }
    return settingsService.downloadSignatureOrNull(signer.id, true)
  },
  { immediate: false },
)

const activePreviewUrl = computed(
  () => pendingPreviewUrl.value ?? existingSignatureAsset.objectUrl.value,
)

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: signerFormSchema,
  initialValues: {
    employeeId: '',
    name: '',
    title: '',
    nip: '',
    isDefault: false,
    isActive: true,
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing], prev) => {
    const wasOpen = prev?.[0] ?? false
    const prevEditing = prev?.[1] ?? null
    if (isOpen && wasOpen && prevEditing === null && editing !== null) {
      return
    }
    clearPendingFile()
    if (!isOpen) {
      existingSignatureAsset.clear()
      return
    }
    resetForm({
      values: {
        employeeId: editing?.employeeId ?? '',
        name: editing?.name ?? '',
        title: editing?.title ?? '',
        nip: editing?.nip ?? '',
        isDefault: editing?.isDefault ?? false,
        isActive: editing?.isActive ?? true,
      },
    })
    if (editing?.signatureStorageKey) {
      void existingSignatureAsset.reload()
    } else {
      existingSignatureAsset.clear()
    }
  },
  { immediate: true },
)

function fillFromEmployee(employee: EmployeeLookupItem | null): void {
  setFieldValue('employeeId', employee?.id ?? '')
  if (!employee) return
  setFieldValue('name', employee.name)
  setFieldValue('nip', employee.nip ?? '')
  if (!values.title.trim()) setFieldValue('title', employee.positions[0] ?? '')
}

function handleSignatureSelect(file: File): void {
  clearPendingFile()
  pendingFile.value = file
  if (typeof URL.createObjectURL === 'function') {
    pendingPreviewUrl.value = URL.createObjectURL(file)
  }
}

const onSubmit = handleSubmit((form) => {
  const payload = {
    employeeId: form.employeeId || null,
    name: form.name.trim(),
    title: form.title.trim(),
    nip: form.nip.trim() || null,
    isDefault: form.isDefault,
    isActive: form.isActive,
  }
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: payload,
      signatureFile: pendingFile.value,
    })
    return
  }
  emit('create', {
    data: payload,
    signatureFile: pendingFile.value,
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Penandatangan' : 'Tambah Penandatangan'"
    description="Kelola data pejabat penandatangan dan gambar tanda tangan digital."
    data-testid="signer-form-dialog"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <SignerEmployeeField
      :linked="Boolean(values.employeeId)"
      :disabled="submitting"
      @picked="fillFromEmployee"
    />

    <SignerFormFields
      :linked="Boolean(values.employeeId)"
      :is-default="values.isDefault"
      :is-active="values.isActive"
      :disabled="submitting"
      @update:is-default="setFieldValue('isDefault', $event)"
      @update:is-active="setFieldValue('isActive', $event)"
    />

    <SignerSignatureUpload
      :preview-url="activePreviewUrl"
      :file-name="pendingFile?.name ?? null"
      :disabled="submitting"
      @select="handleSignatureSelect"
      @clear="clearPendingFile"
    />
  </FormDialog>
</template>
