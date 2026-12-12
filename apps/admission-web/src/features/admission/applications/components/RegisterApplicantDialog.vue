<script setup lang="ts">
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="open"
    @update:open="handleOpenChange"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Tambah Pendaftar</DialogTitle>
        <DialogDescription>
          Buat akun untuk calon santri. Setelah akun dibuat, Anda dapat langsung
          melengkapi formulirnya.
        </DialogDescription>
      </DialogHeader>

      <div class="min-h-0 flex-1 overflow-y-auto">
        <form
          id="register-applicant-form"
          class="dialog-body grid grid-cols-1 items-start gap-x-4 gap-y-2 sm:grid-cols-2"
          @submit.prevent="onSubmit"
        >
          <RegisterApplicantFields
            :waves="waves"
            :grades="grades"
            :is-submitting="isSubmitting"
            :error-message="errorMessage"
          />
        </form>
      </div>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="handleOpenChange(false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="register-applicant-form"
          :disabled="isSubmitting || waves.length === 0"
        >
          <Loader2
            v-if="isSubmitting"
            class="size-4 animate-spin"
          />
          {{ isSubmitting ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
