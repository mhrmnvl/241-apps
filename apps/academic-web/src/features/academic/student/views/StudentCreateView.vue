<script setup lang="ts">
import { useRouter } from 'vue-router'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import {
  AddressFields,
  PersonFields,
  StepFormCard,
} from '@mts241alikhlash/platform/multi-step-form'
import StudentAcademicStep from '../components/create/StudentAcademicStep.vue'
import StudentParentStep from '../components/create/StudentParentStep.vue'
import StudentReviewStep from '../components/create/StudentReviewStep.vue'
import { useStudentCreateForm } from '../composables/useStudentCreateForm'
import type { StudentWizardParent } from '../types'

const router = useRouter()

const {
  steps,
  activeStep,
  submitting,
  mobileVisibleStepValues,
  goToStep,
  next,
  back,
  values,
  hasChanges,
  updateField,
  address,
  hasAddress,
  parents,
  addParent,
  removeParent,
  grades,
  filteredClassrooms,
  occupations,
  canReadOccupations,
  submit,
} = useStudentCreateForm()

function handleUpdateParent(
  index: number,
  patch: Partial<StudentWizardParent>,
) {
  const target = parents.value[index]
  if (!target) return
  parents.value[index] = { ...target, ...patch }
}
</script>

<template>
  <StepFormCard
    title="Tambah Siswa Baru"
    back-label="Kembali ke daftar siswa"
    submit-label="Simpan Siswa"
    :steps="steps"
    :active-step="activeStep"
    :mobile-visible-step-values="mobileVisibleStepValues"
    :submitting="submitting"
    @leave="void router.push('/student')"
    @go-to-step="void goToStep($event)"
    @back="back"
    @next="void next()"
    @submit="void submit()"
  >
    <PersonFields v-show="activeStep === 1" />

    <StudentAcademicStep
      v-show="activeStep === 2"
      :grades="grades"
      :filtered-classrooms="filteredClassrooms"
      @clear-classroom="updateField('classroomId', '')"
    />

    <AddressFields
      v-if="activeStep === 3"
      v-model="address"
    />

    <StudentParentStep
      v-if="activeStep === 4"
      :parents="parents"
      :occupations="occupations"
      :can-read-occupations="canReadOccupations"
      @add-parent="addParent"
      @remove-parent="removeParent"
      @update-parent="handleUpdateParent"
    />

    <StudentReviewStep
      v-if="activeStep === 5"
      :values="values"
      :address="address"
      :has-address="hasAddress"
      :parents="parents"
    />
  </StepFormCard>
  <UnsavedChangesDialog :has-changes="hasChanges" />
</template>
