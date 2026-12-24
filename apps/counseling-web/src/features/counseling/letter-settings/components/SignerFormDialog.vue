<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { EmployeeRef } from '@/features/counseling/references/types'
import {
  signerFormSchema,
  toCreateSignerInput,
  toUpdateSignerInput,
} from '../schemas/letterSettingsSchema'
import type {
  CreateSignerInput,
  LetterSigner,
  SignerRoleSlot,
  UpdateSignerInput,
} from '../types'
import SignerFormFields from './SignerFormFields.vue'
import SignerSignatureUploadBox from './SignerSignatureUploadBox.vue'

const props = defineProps<{
  open: boolean
  editing: LetterSigner | null
  employees: readonly EmployeeRef[]
  submitting?: boolean
  uploadingSignature?: boolean
  errorMessage?: string | null
  uploadSignature: (payload: {
    id: string
    file: File
  }) => Promise<LetterSigner>
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateSignerInput]
  update: [payload: { id: string; data: UpdateSignerInput }]
}>()

const { handleSubmit, resetForm, setFieldValue, values } = useForm({
  validationSchema: signerFormSchema,
  initialValues: {
    employeeId: '',
    userId: '',
    name: '',
    title: '',
    nip: '',
    roleSlot: 'PRINCIPAL' as SignerRoleSlot,
    isDefault: false,
    isActive: true,
  },
})

watch(
  () => [props.open, props.editing?.id ?? null] as const,
  ([isOpen, editingId], prev) => {
    const wasOpen = prev?.[0] ?? false
    const prevId = prev?.[1] ?? null
    if (!isOpen || (wasOpen && editingId === prevId)) return
    const editing = props.editing
    resetForm({
      values: {
        employeeId: editing?.employeeId ?? '',
        userId: editing?.userId ?? '',
        name: editing?.name ?? '',
        title: editing?.title ?? '',
        nip: editing?.nip ?? '',
        roleSlot: editing?.roleSlot ?? 'PRINCIPAL',
        isDefault: editing?.isDefault ?? false,
        isActive: editing?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

function onEmployeePicked(employeeId: string) {
  if (!employeeId) {
    setFieldValue('userId', '')
    return
  }
  const emp = props.employees.find((item) => item.id === employeeId)
  if (!emp) return
  setFieldValue('userId', emp.userId)
  if (emp.fullName) setFieldValue('name', emp.fullName)
  setFieldValue('nip', emp.nip ?? '')
  if (!values.title.trim() && emp.positions[0]) {
    setFieldValue('title', emp.positions[0])
  }
}

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', { id: props.editing.id, data: toUpdateSignerInput(form) })
    return
  }
  emit('create', toCreateSignerInput(form))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Penandatangan' : 'Tambah Penandatangan'"
    description="Atur identitas pejabat penandatangan dan gambar tanda tangan digital."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <SignerFormFields
      :employees="employees"
      :linked="Boolean(values.employeeId)"
      :disabled="submitting"
      @employee-picked="onEmployeePicked"
    />

    <SignerSignatureUploadBox
      v-if="editing"
      :signer="editing"
      :uploading="uploadingSignature"
      :upload-signature="uploadSignature"
    />
  </FormDialog>
</template>
