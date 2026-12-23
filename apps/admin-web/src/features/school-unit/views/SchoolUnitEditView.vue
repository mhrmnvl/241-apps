<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { Check } from '@lucide/vue'
import { BackButton } from '@mts241alikhlash/ui'
import { Card, CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
import {
  Stepper,
  StepperIndicator,
  StepperItem,
  StepperSeparator,
  StepperTrigger,
} from '@mts241alikhlash/ui/stepper'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import SchoolUnitAddressForm from '../components/SchoolUnitAddressForm.vue'
import SchoolUnitInfoForm from '../components/SchoolUnitInfoForm.vue'
import { useSchoolUnit } from '../composables/useSchoolUnit'
import type { CreateAddressPayload, CreateSchoolUnitPayload } from '../types'

const router = useRouter()
const activeStep = ref(1)
const unitFormError = ref<string | null>(null)
const addressFormError = ref<string | null>(null)

const steps = [
  { value: 1, title: 'Informasi Lembaga' },
  { value: 2, title: 'Lokasi Lembaga' },
]

const { schoolUnit, address, saveUnitMutation, saveAddressMutation } =
  useSchoolUnit()

async function handleSaveSchoolUnit(payload: CreateSchoolUnitPayload) {
  unitFormError.value = null
  try {
    await saveUnitMutation.mutateAsync(payload)
    activeStep.value = 2
  } catch (error: unknown) {
    unitFormError.value = readServiceError(
      error,
      'Gagal menyimpan informasi unit sekolah.',
    )
  }
}

async function handleSaveAddress(payload: CreateAddressPayload) {
  addressFormError.value = null
  try {
    await saveAddressMutation.mutateAsync(payload)
    void router.push('/school-unit')
  } catch (error: unknown) {
    addressFormError.value = readServiceError(
      error,
      'Gagal menyimpan alamat unit sekolah.',
    )
  }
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
            label="Kembali ke profil sekolah"
            @click="() => void router.push('/school-unit')"
          />
          <CardTitle size="lg">Ubah Profil Sekolah</CardTitle>
        </div>
      </CardHeader>

      <div class="w-full">
        <div class="px-6 py-3 border-b">
          <Stepper
            v-model="activeStep"
            class="flex items-center justify-center gap-2 w-full max-w-md mx-auto"
          >
            <StepperItem
              v-for="step in steps"
              :key="step.value"
              :step="step.value"
              class="flex items-center gap-2 group"
            >
              <StepperTrigger
                class="flex items-center gap-3 cursor-pointer outline-none shrink-0"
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
                class="w-6 sm:w-10 h-0.5 bg-muted"
              />
            </StepperItem>
          </Stepper>

          <div class="mt-3 text-center">
            <span
              class="text-xs font-semibold text-muted-foreground uppercase tracking-wider"
            >
              Langkah {{ activeStep }} dari {{ steps.length }}
            </span>
            <p class="text-sm font-semibold text-foreground">
              {{ steps.find((s) => s.value === activeStep)?.title }}
            </p>
          </div>
        </div>

        <SchoolUnitInfoForm
          v-if="activeStep === 1"
          :school-unit="schoolUnit"
          :form-error="unitFormError"
          :is-saving="saveUnitMutation.isPending.value"
          @cancel="() => void router.push('/school-unit')"
          @save="handleSaveSchoolUnit"
        />

        <SchoolUnitAddressForm
          v-if="activeStep === 2"
          :address="address"
          :form-error="addressFormError"
          :is-saving="saveAddressMutation.isPending.value"
          @cancel="activeStep = 1"
          @save="handleSaveAddress"
        />
      </div>
    </Card>
  </div>
</template>
