<script setup lang="ts">
import { useRouter } from 'vue-router'
import { Check } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import {
  Stepper,
  StepperIndicator,
  StepperItem,
  StepperSeparator,
  StepperTrigger,
} from '@mts241alikhlash/ui/stepper'
import { AddressFields } from '@/features/academic/shared/multi-step-form'
import StudentAcademicStep from '../components/create/StudentAcademicStep.vue'
import StudentParentStep from '../components/create/StudentParentStep.vue'
import StudentProfileStep from '../components/create/StudentProfileStep.vue'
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar siswa"
            @click="router.push('/student')"
          />
          <CardTitle size="lg">Tambah Siswa Baru</CardTitle>
        </div>
      </CardHeader>

      <div class="border-b px-6 py-4">
        <Stepper
          :model-value="activeStep"
          class="mx-auto flex w-full max-w-md items-center justify-center gap-1 sm:gap-2"
          @update:model-value="(v) => void goToStep(Number(v))"
        >
          <StepperItem
            v-for="step in steps"
            :key="step.value"
            :step="step.value"
            class="group flex items-center gap-1 transition-all duration-300 sm:gap-2"
            :class="{
              'hidden sm:flex': !mobileVisibleStepValues.includes(step.value),
            }"
          >
            <StepperTrigger
              class="flex shrink-0 cursor-pointer items-center gap-1 outline-none sm:gap-2"
            >
              <StepperIndicator class="shrink-0">
                <Check
                  v-if="activeStep > step.value"
                  class="size-4"
                />
                <span v-else>{{ step.value }}</span>
              </StepperIndicator>
            </StepperTrigger>
            <StepperSeparator
              v-if="step.value < steps.length"
              class="h-0.5 w-3 bg-muted transition-all duration-300 sm:w-10"
              :class="{
                'hidden sm:block': !(
                  mobileVisibleStepValues.includes(step.value) &&
                  mobileVisibleStepValues.includes(step.value + 1)
                ),
              }"
            />
          </StepperItem>
        </Stepper>

        <div class="mt-3 text-center">
          <span
            class="text-xs font-semibold tracking-wider text-muted-foreground uppercase"
          >
            Langkah {{ activeStep }} dari {{ steps.length }}
          </span>
          <p class="text-sm font-semibold text-foreground">
            {{ steps.find((s) => s.value === activeStep)?.title }}
          </p>
        </div>
      </div>

      <div class="px-6 py-5">
        <StudentProfileStep v-show="activeStep === 1" />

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
      </div>

      <div
        class="flex items-center justify-between border-t bg-background px-6 py-4"
      >
        <Button
          variant="outline"
          :disabled="submitting"
          @click="back"
        >
          {{ activeStep === 1 ? 'Batal' : 'Kembali' }}
        </Button>
        <Button
          v-if="activeStep < 5"
          @click="next"
        >
          Lanjut
        </Button>
        <Button
          v-else
          :disabled="submitting"
          @click="submit"
        >
          {{ submitting ? 'Menyimpan...' : 'Simpan Siswa' }}
        </Button>
      </div>
    </Card>
  </div>
</template>
