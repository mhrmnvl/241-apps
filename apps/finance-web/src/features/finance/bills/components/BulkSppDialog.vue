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
  BulkSppPayload,
  BulkSppResult,
  ClassroomRefItem,
  FeeTypeItem,
  GradeRefItem,
  SemesterRefItem,
  StudentRefItem,
} from '../../shared/types'
import { useBulkSppForm } from '../composables/useBulkSppForm'
import BulkSppPeriodFields from './BulkSppPeriodFields.vue'
import BulkSppResultPanel from './BulkSppResultPanel.vue'
import BulkSppTargetFields from './BulkSppTargetFields.vue'

const props = defineProps<{
  open: boolean
  feeTypes: FeeTypeItem[]
  academicYears: AcademicYearRefItem[]
  semesters: SemesterRefItem[]
  grades: GradeRefItem[]
  classrooms: ClassroomRefItem[]
  students: StudentRefItem[]
  result: BulkSppResult | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: BulkSppPayload]
  resetResult: []
}>()

const {
  studentSearch,
  monthlyFeeTypes,
  values,
  errors,
  filteredSemesters,
  filteredClassrooms,
  filteredStudents,
  handleAcademicYearChange,
  selectTargetMode,
  toggleManualStudent,
  onSubmit,
} = useBulkSppForm(props, (payload) => emit('submit', payload))
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !submitting && emit('update:open', value)"
  >
    <DialogContent
      size="xl"
      data-testid="bulk-spp-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>Generate Tagihan SPP Massal</DialogTitle>
        <DialogDescription>
          Terbitkan tagihan bulanan secara idempoten dengan penerapan otomatis
          keringanan santri yang berlaku.
        </DialogDescription>
      </DialogHeader>

      <BulkSppResultPanel
        v-if="result"
        :result="result"
        @reset-result="emit('resetResult')"
        @close="emit('update:open', false)"
      />

      <form
        v-else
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

          <BulkSppPeriodFields
            :monthly-fee-types="monthlyFeeTypes"
            :academic-years="academicYears"
            :filtered-semesters="filteredSemesters"
            :submitting="submitting"
            @academic-year-change="handleAcademicYearChange"
          />

          <BulkSppTargetFields
            v-model:student-search="studentSearch"
            :target-mode="values.targetMode"
            :grades="grades"
            :filtered-classrooms="filteredClassrooms"
            :filtered-students="filteredStudents"
            :selected-user-ids="values.userIds ?? []"
            :user-ids-error="errors.userIds"
            :submitting="submitting"
            @select-target-mode="selectTargetMode"
            @toggle-student="toggleManualStudent"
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
            {{ submitting ? 'Memproses...' : 'Generate Tagihan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
