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
import { AddressFields } from '@mts241alikhlash/platform/multi-step-form'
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            label="Kembali ke daftar pegawai"
            @click="void router.push('/staff')"
          />
          <CardTitle size="lg">Tambah Pegawai Baru</CardTitle>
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
            class="text-xs font-semibold uppercase tracking-wider text-muted-foreground"
          >
            Langkah {{ activeStep }} dari {{ steps.length }}
          </span>
          <p class="text-sm font-semibold text-foreground">
            {{ steps.find((s) => s.value === activeStep)?.title }}
          </p>
        </div>
      </div>

      <div class="px-6 py-4">
        <EmployeeProfileStep v-show="activeStep === 1" />

        <EmployeeEmploymentStep
          v-show="activeStep === 2"
          v-model:kategori="kategori"
          :employment-types="employmentTypes"
          :category-options="categoryOptions"
          :filtered-positions="filteredPositions"
          @clear-primary-position="clearPrimaryPosition"
        />

        <div v-if="activeStep === 3">
          <AddressFields v-model="address" />
        </div>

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
      </div>

      <div
        class="flex items-center justify-between border-t bg-background px-6 py-4"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="submitting"
          @click="back"
        >
          {{ activeStep === 1 ? 'Batal' : 'Kembali' }}
        </Button>
        <Button
          v-if="activeStep < 5"
          type="button"
          @click="next"
        >
          Lanjut
        </Button>
        <Button
          v-else
          type="button"
          :disabled="submitting"
          @click="void submit()"
        >
          {{ submitting ? 'Menyimpan...' : 'Simpan Pegawai' }}
        </Button>
      </div>
    </Card>
  </div>
</template>
