<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { Check, Loader2, Save } from '@lucide/vue'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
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
import SchoolUnitSocialMediaForm from '../components/SchoolUnitSocialMediaForm.vue'
import { useSchoolUnit } from '../composables/useSchoolUnit'
import type {
  CreateAddressPayload,
  CreateSchoolUnitPayload,
  ReplaceSocialMediasPayload,
} from '../types'

const router = useRouter()
const activeStep = ref(1)
const unitFormError = ref<string | null>(null)
const addressFormError = ref<string | null>(null)
const socialMediaFormError = ref<string | null>(null)

const steps = [
  {
    value: 1,
    title: 'Informasi Lembaga',
    form: 'school-unit-info-form',
    saveLabel: 'Simpan & Lanjutkan',
  },
  {
    value: 2,
    title: 'Lokasi Lembaga',
    form: 'school-unit-address-form',
    saveLabel: 'Simpan & Lanjutkan',
  },
  {
    value: 3,
    title: 'Media Sosial',
    form: 'school-unit-social-media-form',
    saveLabel: 'Simpan',
  },
]
const currentStep = computed(
  () => steps.find((step) => step.value === activeStep.value) ?? steps[0],
)

const {
  schoolUnit,
  address,
  isLoading,
  isFetching,
  loadError,
  reload,
  saveUnitMutation,
  saveAddressMutation,
  saveSocialMediasMutation,
} = useSchoolUnit()

const isSaving = computed(
  () =>
    saveUnitMutation.isPending.value ||
    saveAddressMutation.isPending.value ||
    saveSocialMediasMutation.isPending.value,
)

function goBack() {
  void router.push('/school-unit')
}

function handleCancel() {
  if (activeStep.value === 1) goBack()
  else activeStep.value -= 1
}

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
    activeStep.value = 3
  } catch (error: unknown) {
    addressFormError.value = readServiceError(
      error,
      'Gagal menyimpan alamat unit sekolah.',
    )
  }
}

async function handleSaveSocialMedias(payload: ReplaceSocialMediasPayload) {
  socialMediaFormError.value = null
  try {
    await saveSocialMediasMutation.mutateAsync(payload)
    goBack()
  } catch (error: unknown) {
    socialMediaFormError.value = readServiceError(
      error,
      'Gagal menyimpan media sosial sekolah.',
    )
  }
}
</script>

<template>
  <PageCard
    title="Ubah Profil Sekolah"
    back-label="Kembali ke profil sekolah"
    @back="goBack"
  >
    <Skeleton
      v-if="isLoading"
      class="h-64 w-full rounded-lg"
    />

    <ServiceUnavailable
      v-else-if="loadError"
      subject="Profil sekolah"
      :message="loadError"
      :retry="reload"
      :is-retrying="isFetching"
    />

    <template v-else>
      <div class="space-y-2 text-center">
        <Stepper
          v-model="activeStep"
          :linear="!schoolUnit.id"
          class="mx-auto flex w-full max-w-md items-center justify-center gap-2"
        >
          <StepperItem
            v-for="step in steps"
            :key="step.value"
            :step="step.value"
            class="group flex items-center gap-2"
          >
            <StepperTrigger
              :aria-label="step.title"
              class="flex shrink-0 cursor-pointer items-center gap-3 outline-none"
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
              class="h-0.5 w-6 bg-muted sm:w-10"
            />
          </StepperItem>
        </Stepper>
        <p class="text-muted-foreground">
          Langkah {{ activeStep }} dari {{ steps.length }}
        </p>
        <p class="font-semibold">{{ currentStep.title }}</p>
      </div>

      <SchoolUnitInfoForm
        v-if="activeStep === 1"
        id="school-unit-info-form"
        :school-unit="schoolUnit"
        :form-error="unitFormError"
        :is-saving="isSaving"
        @save="handleSaveSchoolUnit"
      />
      <SchoolUnitAddressForm
        v-else-if="activeStep === 2"
        id="school-unit-address-form"
        :address="address"
        :form-error="addressFormError"
        :is-saving="isSaving"
        @save="handleSaveAddress"
      />
      <SchoolUnitSocialMediaForm
        v-else
        id="school-unit-social-media-form"
        :form-error="socialMediaFormError"
        :is-saving="isSaving"
        @save="handleSaveSocialMedias"
      />
    </template>

    <template #footer>
      <Button
        type="button"
        variant="outline"
        :disabled="isSaving"
        @click="handleCancel"
      >
        Batal
      </Button>
      <Button
        type="submit"
        :form="currentStep.form"
        data-testid="save-school-unit-button"
        :disabled="isSaving || isLoading || Boolean(loadError)"
      >
        <Loader2
          v-if="isSaving"
          class="animate-spin"
        />
        <Save v-else />
        {{ currentStep.saveLabel }}
      </Button>
    </template>
  </PageCard>
</template>
