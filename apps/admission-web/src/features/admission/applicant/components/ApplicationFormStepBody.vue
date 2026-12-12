<script setup lang="ts">
import { ref } from 'vue'
import type { PreviewableFile } from '../../shared/types'
import type { StepValidator } from '../composables/useApplicationStepSave'
import type { CompletenessItem } from '../domain/applicationCompleteness'
import type {
  AchievementForm,
  AddressForm,
  FormApplicationRecord,
  ParentForm,
  ParentRelation,
  PaymentForm,
  PersonalForm,
  ScholarshipForm,
  SchoolForm,
} from '../types'
import AchievementsStep from './AchievementsStep.vue'
import AddressStep from './AddressStep.vue'
import DocumentsStep from './DocumentsStep.vue'
import ParentsStep from './ParentsStep.vue'
import PaymentStep from './PaymentStep.vue'
import PersonalDataStep from './PersonalDataStep.vue'
import ReviewStep from './ReviewStep.vue'
import SchoolStep from './SchoolStep.vue'

defineProps<{
  step: number
  application: FormApplicationRecord
  editable: boolean
  paymentEditable: boolean
  busy: boolean
  guardianRelation: ParentRelation
  documentFiles: Record<string, File | null>
  uploadingDoc: string | null
  paymentFile: File | null
  uploadingPayment: boolean
  completeness: CompletenessItem[]
  onChooseGuardian: (relation: ParentRelation) => void
  onUploadAttachment: (file: File) => Promise<{ id: string }>
  onDocFileChange: (typeCode: string, event: Event) => void
  onClearDocFile: (typeCode: string) => void
  onUploadDoc: (typeCode: string) => Promise<boolean>
  onPaymentFileChange: (event: Event) => void
  onUploadPayment: () => Promise<void>
  onGoToStep: (step: number) => void
  onPreview?: (file: PreviewableFile) => void
}>()

const personal = defineModel<PersonalForm>('personal', { required: true })
const parents = defineModel<ParentForm[]>('parents', { required: true })
const address = defineModel<AddressForm>('address', { required: true })
const school = defineModel<SchoolForm>('school', { required: true })
const achievements = defineModel<AchievementForm[]>('achievements', {
  required: true,
})
const scholarships = defineModel<ScholarshipForm[]>('scholarships', {
  required: true,
})
const payment = defineModel<PaymentForm>('payment', { required: true })

const personalStepRef = ref<StepValidator | null>(null)
const parentsStepRef = ref<StepValidator | null>(null)
const addressStepRef = ref<StepValidator | null>(null)
const schoolStepRef = ref<StepValidator | null>(null)
const achievementsStepRef = ref<StepValidator | null>(null)

function validatorFor(stepIndex: number): StepValidator | null {
  const map: Record<number, StepValidator | null> = {
    0: personalStepRef.value,
    1: parentsStepRef.value,
    2: addressStepRef.value,
    3: schoolStepRef.value,
    4: achievementsStepRef.value,
  }
  return map[stepIndex] ?? null
}

defineExpose({ validatorFor })
</script>

<template>
  <PersonalDataStep
    v-if="step === 0"
    ref="personalStepRef"
    v-model="personal"
    :editable="editable"
  />
  <ParentsStep
    v-else-if="step === 1"
    ref="parentsStepRef"
    v-model="parents"
    :editable="editable"
    :guardian-relation="guardianRelation"
    :on-choose-guardian="onChooseGuardian"
  />
  <AddressStep
    v-else-if="step === 2"
    ref="addressStepRef"
    v-model="address"
    v-model:parents="parents"
    :editable="editable"
  />
  <SchoolStep
    v-else-if="step === 3"
    ref="schoolStepRef"
    v-model="school"
    :editable="editable"
  />
  <AchievementsStep
    v-else-if="step === 4"
    ref="achievementsStepRef"
    v-model:achievements="achievements"
    v-model:scholarships="scholarships"
    :editable="editable && !busy"
    :upload-attachment="onUploadAttachment"
  />
  <DocumentsStep
    v-else-if="step === 5"
    :document-types="application.documentTypes"
    :documents="application.documents"
    :document-files="documentFiles"
    :uploading-doc="uploadingDoc"
    :editable="editable"
    :on-file-change="onDocFileChange"
    :on-clear-file="onClearDocFile"
    :on-upload="onUploadDoc"
  />
  <PaymentStep
    v-else-if="step === 6"
    v-model="payment"
    :application-payment="application.payment ?? null"
    :editable="paymentEditable"
    :wave-full="application.waveIsFull"
    :payment-file="paymentFile"
    :uploading-payment="uploadingPayment"
    :on-file-change="onPaymentFileChange"
    :on-upload="onUploadPayment"
    :on-preview="onPreview"
  />
  <ReviewStep
    v-else
    :personal="personal"
    :parents="parents"
    :address="address"
    :school="school"
    :application="application"
    :editable="editable"
    :completeness="completeness"
    :on-go-to-step="onGoToStep"
  />
</template>
