<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
} from '@mts241alikhlash/ui/card'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { computed, ref } from 'vue'
import { useFilePreview } from '../../shared/composables/useFilePreview'
import AdmissionStepNav from '../components/AdmissionStepNav.vue'
import ApplicationFormDialogs from '../components/ApplicationFormDialogs.vue'
import ApplicationFormEmpty from '../components/ApplicationFormEmpty.vue'
import ApplicationFormStepBody from '../components/ApplicationFormStepBody.vue'
import SubmitConfirmButton from '../components/SubmitConfirmButton.vue'
import {
  APPLICATION_STEPS,
  useApplicationFormController,
} from '../composables/useApplicationFormController'
import type { StepValidator } from '../composables/useApplicationStepSave'
import type { ApplicationFormSource } from '../types'

const props = defineProps<{
  adminSource?: ApplicationFormSource
  adminApplicationId?: string
}>()

const { can } = useRoleGuard()
const isAdmin = computed(() => can('admissions.read'))
const preview = useFilePreview()
const stepContent = ref<HTMLElement | null>(null)
const formRoot = ref<HTMLElement | null>(null)
const stepBodyRef = ref<{
  validatorFor: (step: number) => StepValidator | null
} | null>(null)
const ctrl = useApplicationFormController(props, {
  stepContent,
  formRoot,
  stepBodyRef,
})

useBreadcrumbs(() => {
  const name = ctrl.application.value?.fullName
  if (!ctrl.isAdminForm.value || !name || !props.adminApplicationId) return null
  return [
    { title: 'Admin PSB', href: '/admin' },
    { title: 'Pendaftar', href: '/admin/applicants' },
    { title: name, href: `/admin/applicants/${props.adminApplicationId}` },
    { title: 'Formulir' },
  ]
})
</script>

<template>
  <div
    v-if="ctrl.loading.value"
    class="p-6 text-control text-muted-foreground"
  >
    Memuat formulir…
  </div>
  <div
    v-else-if="ctrl.application.value && !ctrl.loadFailed.value"
    ref="formRoot"
    class="space-y-4 p-4 sm:p-6"
  >
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <BackButton
          label="Kembali"
          :to="
            ctrl.isAdminForm.value && adminApplicationId
              ? `/admin/applicants/${adminApplicationId}`
              : '/registration'
          "
        />
        <div>
          <h1 class="text-xl font-semibold">Formulir Pendaftaran</h1>
          <p class="text-xs text-muted-foreground">
            {{ ctrl.application.value.registrationNumber }} ·
            {{ ctrl.application.value.fullName }}
          </p>
        </div>
      </div>
      <Button
        v-if="!ctrl.isAdminForm.value"
        variant="outline"
        size="sm"
        @click="ctrl.showIntro.value = true"
      >
        Ketentuan
      </Button>
    </div>

    <Card gap="none">
      <CardHeader standard>
        <AdmissionStepNav
          :steps="APPLICATION_STEPS"
          :current-step="ctrl.stepSave.currentStep.value"
          :disabled="ctrl.stepSave.isSaving.value || ctrl.isSubmitting.value"
          :flagged="ctrl.flaggedSteps.value"
          @select="ctrl.stepSave.goToStep"
        />
      </CardHeader>
      <CardContent class="p-4">
        <div
          ref="stepContent"
          class="space-y-4"
        >
          <h2 class="text-base font-medium">
            {{ APPLICATION_STEPS[ctrl.stepSave.currentStep.value] }}
          </h2>
          <ApplicationFormStepBody
            ref="stepBodyRef"
            v-model:personal="ctrl.formState.personal.value"
            v-model:parents="ctrl.formState.parents.value"
            v-model:address="ctrl.formState.address.value"
            v-model:school="ctrl.formState.school.value"
            v-model:achievements="ctrl.formState.achievements.value"
            v-model:scholarships="ctrl.formState.scholarships.value"
            v-model:payment="ctrl.formState.payment.value"
            :step="ctrl.stepSave.currentStep.value"
            :application="ctrl.application.value"
            :editable="ctrl.editable.value"
            :payment-editable="ctrl.paymentEditable.value"
            :busy="ctrl.stepSave.isSaving.value || ctrl.isSubmitting.value"
            :guardian-relation="ctrl.formState.guardianRelation.value"
            :document-files="ctrl.uploads.documentFiles.value"
            :uploading-doc="ctrl.uploads.uploadingDoc.value"
            :payment-file="ctrl.uploads.paymentFile.value"
            :uploading-payment="ctrl.uploads.uploadingPayment.value"
            :completeness="ctrl.completeness.value"
            :on-choose-guardian="ctrl.formState.setGuardian"
            :on-upload-attachment="ctrl.source.uploadAttachment"
            :on-doc-file-change="ctrl.uploads.onDocumentFileChange"
            :on-clear-doc-file="ctrl.uploads.clearDocumentFile"
            :on-upload-doc="ctrl.uploads.uploadDocument"
            :on-payment-file-change="ctrl.uploads.onPaymentFileChange"
            :on-upload-payment="ctrl.uploads.uploadPayment"
            :on-go-to-step="ctrl.stepSave.goToStep"
            :on-preview="
              ctrl.isAdminForm.value && isAdmin ? preview.show : undefined
            "
          />
        </div>
        <p
          v-if="ctrl.stepSave.saveMessage.value"
          :role="ctrl.stepSave.saveFailed.value ? 'alert' : 'status'"
          class="mt-4 text-control text-muted-foreground"
        >
          {{ ctrl.stepSave.saveMessage.value }}
        </p>
      </CardContent>
      <CardFooter
        :class="
          ctrl.stepSave.currentStep.value === 0
            ? 'justify-end'
            : 'justify-between'
        "
      >
        <Button
          v-if="ctrl.stepSave.currentStep.value > 0"
          variant="outline"
          size="sm"
          :disabled="ctrl.stepSave.isSaving.value || ctrl.isSubmitting.value"
          @click="ctrl.stepSave.previousStep"
        >
          Sebelumnya
        </Button>
        <Button
          v-if="ctrl.stepSave.currentStep.value < APPLICATION_STEPS.length - 1"
          size="sm"
          :disabled="ctrl.stepSave.isSaving.value || ctrl.isSubmitting.value"
          @click="ctrl.stepSave.nextStep"
        >
          {{ ctrl.stepSave.isSaving.value ? 'Menyimpan…' : 'Selanjutnya' }}
        </Button>
        <span
          v-else-if="ctrl.editable.value && ctrl.waveClosed.value"
          class="text-control text-destructive"
        >
          Gelombang ini sudah ditutup; formulir tidak dapat dikirim.
        </span>
        <SubmitConfirmButton
          v-else-if="ctrl.editable.value"
          size="sm"
          :disabled="!ctrl.canSubmit.value"
          :submitting="ctrl.isSubmitting.value"
          @confirm="ctrl.submitApplication"
        />
      </CardFooter>
    </Card>

    <ApplicationFormDialogs
      :application="ctrl.application.value"
      :academic-year-name="
        ctrl.application.value.wave?.academicYear?.name ?? null
      "
      :show-intro="ctrl.showIntro.value"
      :intro-requires-agreement="ctrl.introRequiresAgreement.value"
      :preview-open="preview.open.value"
      :preview-file="preview.file.value"
      @close-intro="ctrl.closeIntro"
      @continue-intro="ctrl.continueIntro"
      @update:preview-open="preview.open.value = $event"
    />
  </div>
  <ApplicationFormEmpty
    v-else
    :is-admin-form="ctrl.isAdminForm.value"
    :is-admin="isAdmin"
    :load-failed="ctrl.loadFailed.value"
    @retry="ctrl.loadApplication"
  />
</template>
