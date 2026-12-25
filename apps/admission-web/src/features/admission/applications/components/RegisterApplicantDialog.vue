<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import type { AdmissionGradeDto } from '../../shared/types'
import { registerApplicantSchema } from '../schemas/registerApplicantSchema'
import type { ActiveWaveDto, RegisterApplicantPayload } from '../types'
import RegisterApplicantFields from './RegisterApplicantFields.vue'

const props = defineProps<{
  open: boolean
  waves: ActiveWaveDto[]
  grades: AdmissionGradeDto[]
  isSubmitting: boolean
  errorMessage: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: RegisterApplicantPayload]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(registerApplicantSchema),
  initialValues: {
    fullName: '',
    email: '',
    phone: '',
    password: '',
    passwordConfirm: '',
    waveId: '',
    admissionType: 'NEW' as const,
    targetGradeId: '',
  },
})

const onSubmit = handleSubmit((parsed) => {
  emit('submit', {
    fullName: parsed.fullName.trim(),
    email: parsed.email.trim(),
    phone: parsed.phone.trim() || undefined,
    password: parsed.password,
    passwordConfirm: parsed.passwordConfirm,
    waveId: parsed.waveId,
    admissionType: parsed.admissionType,
    targetGradeId: parsed.targetGradeId,
  })
})

function handleOpenChange(next: boolean): void {
  if (!next && !props.isSubmitting) resetForm()
  emit('update:open', next)
}
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Pendaftar"
    description="Buat akun untuk calon santri. Setelah akun dibuat, Anda dapat langsung melengkapi formulirnya."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    :submit-disabled="waves.length === 0"
    size="xl"
    two-columns
    @update:open="handleOpenChange"
    @submit="onSubmit"
  >
    <RegisterApplicantFields
      :waves="waves"
      :grades="grades"
      :is-submitting="isSubmitting"
      :error-message="errorMessage"
    />
  </FormDialog>
</template>
