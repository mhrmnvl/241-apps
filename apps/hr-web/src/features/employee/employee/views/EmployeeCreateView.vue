<script setup lang="ts">
import { useRouter } from 'vue-router'
import {
  AddressFields,
  StepFormCard,
} from '@mts241alikhlash/platform/multi-step-form'
import EmployeeEmploymentStep from '../components/create/EmployeeEmploymentStep.vue'
import EmployeePositionStep from '../components/create/EmployeePositionStep.vue'
import EmployeeProfileStep from '../components/create/EmployeeProfileStep.vue'
import EmployeeReviewStep from '../components/create/EmployeeReviewStep.vue'
import { useEmployeeCreateForm } from '../composables/useEmployeeCreateForm'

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
  clearPrimaryPosition,
  kategori,
  categoryOptions,
  filteredPositions,
  address,
  hasAddress,
  extraPositions,
  addPosition,
  removePosition,
  employmentTypes,
  positions,
  submit,
} = useEmployeeCreateForm()
</script>

<template>
  <StepFormCard
    title="Tambah Pegawai Baru"
    back-label="Kembali ke daftar pegawai"
    submit-label="Simpan Pegawai"
    :steps="steps"
    :active-step="activeStep"
    :mobile-visible-step-values="mobileVisibleStepValues"
    :submitting="submitting"
    @leave="void router.push('/staff')"
    @go-to-step="void goToStep($event)"
    @back="back"
    @next="void next()"
    @submit="void submit()"
  >
    <EmployeeProfileStep v-show="activeStep === 1" />

    <EmployeeEmploymentStep
      v-show="activeStep === 2"
      v-model:kategori="kategori"
      :employment-types="employmentTypes"
      :category-options="categoryOptions"
      :filtered-positions="filteredPositions"
      @clear-primary-position="clearPrimaryPosition"
    />

    <AddressFields
      v-if="activeStep === 3"
      v-model="address"
    />

    <EmployeePositionStep
      v-if="activeStep === 4"
      :extra-positions="extraPositions"
      :positions="positions"
      @add-position="addPosition"
      @remove-position="removePosition"
    />

    <EmployeeReviewStep
      v-if="activeStep === 5"
      :values="values"
      :address="address"
      :has-address="hasAddress"
      :extra-positions="extraPositions"
    />
  </StepFormCard>
</template>
