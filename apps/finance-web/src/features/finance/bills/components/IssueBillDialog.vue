<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  AcademicYearRefItem,
  ApplicantRefItem,
  FeePackageItem,
  FeeTypeItem,
  IssueBillPayload,
  SemesterRefItem,
  StudentRefItem,
} from '../../shared/types'
import { useIssueBillForm } from '../composables/useIssueBillForm'
import IssueBillPayerFields from './IssueBillPayerFields.vue'
import IssueBillScheduleFields from './IssueBillScheduleFields.vue'

const props = defineProps<{
  open: boolean
  feeTypes: FeeTypeItem[]
  feePackages: FeePackageItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: IssueBillPayload]
}>()

const {
  values,
  setFieldValue,
  activeFeeTypeOptions,
  activeFeePackageOptions,
  payerOptions,
  semesterOptions,
  selectedFeePackage,
  selectedPackageTotal,
  handleFeeTypeChange,
  handleAcademicYearChange,
  selectPayerKind,
  selectMode,
  onSubmit,
} = useIssueBillForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <FormDialog
    :open="open"
    title="Terbitkan Tagihan"
    description="Terbitkan tagihan per jenis biaya, paket biaya PPDB, atau saldo awal piutang untuk santri atau pendaftar."
    size="xl"
    two-columns
    data-testid="issue-bill-dialog"
    submit-label="Terbitkan Tagihan"
    submitting-label="Menerbitkan..."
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

    <IssueBillPayerFields
      :payer-kind="values.payerKind"
      :mode="values.mode"
      :payer-options="payerOptions"
      :active-fee-type-options="activeFeeTypeOptions"
      :active-fee-package-options="activeFeePackageOptions"
      :selected-fee-package="selectedFeePackage"
      :selected-package-total="selectedPackageTotal"
      :submitting="submitting"
      @select-payer-kind="selectPayerKind"
      @select-mode="selectMode"
      @fee-type-change="handleFeeTypeChange"
    />

    <IssueBillScheduleFields
      :mode="values.mode"
      :period-month="values.periodMonth ?? 'NONE'"
      :due-date="values.dueDate ?? ''"
      :is-opening-balance="values.isOpeningBalance"
      :academic-years="academicYears"
      :semester-options="semesterOptions"
      :submitting="submitting"
      @academic-year-change="handleAcademicYearChange"
      @clear-due-date="setFieldValue('dueDate', '')"
      @update:is-opening-balance="setFieldValue('isOpeningBalance', $event)"
    />

    <FloatingField
      v-slot="{ componentField }"
      name="note"
      label="Catatan (Opsional)"
      class="sm:col-span-2"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="note"
          rows="2"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
