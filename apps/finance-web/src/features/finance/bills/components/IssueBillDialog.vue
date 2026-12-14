<script setup lang="ts">
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="issue-bill-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Terbitkan Tagihan</DialogTitle>
        <DialogDescription>
          Terbitkan tagihan per jenis biaya, paket biaya PPDB, atau saldo awal
          piutang untuk santri atau pendaftar.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="grid gap-4 sm:grid-cols-2">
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
            @update:is-opening-balance="
              setFieldValue('isOpeningBalance', $event)
            "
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
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menerbitkan...' : 'Terbitkan Tagihan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
