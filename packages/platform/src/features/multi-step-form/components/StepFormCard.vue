<script setup lang="ts">
import { Check, Loader2 } from '@lucide/vue'
import { PageCard } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Stepper,
  StepperIndicator,
  StepperItem,
  StepperSeparator,
  StepperTrigger,
} from '@mts241alikhlash/ui/stepper'
import type { WizardStep } from '../types'

defineProps<{
  title: string
  backLabel: string
  submitLabel: string
  steps: readonly WizardStep[]
  activeStep: number
  mobileVisibleStepValues: readonly number[]
  submitting: boolean
}>()

const emit = defineEmits<{
  leave: []
  goToStep: [step: number]
  back: []
  next: []
  submit: []
}>()
</script>

<template>
  <PageCard
    :title="title"
    :back-label="backLabel"
    @back="emit('leave')"
  >
    <div class="border-b pb-4">
      <Stepper
        :model-value="activeStep"
        class="mx-auto flex w-full max-w-md items-center justify-center gap-1 sm:gap-2"
        @update:model-value="emit('goToStep', Number($event))"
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
        <span class="text-xs font-semibold text-muted-foreground">
          Langkah {{ activeStep }} dari {{ steps.length }}
        </span>
        <p class="font-semibold">
          {{ steps.find((s) => s.value === activeStep)?.title }}
        </p>
      </div>
    </div>

    <slot />

    <template #footer>
      <Button
        type="button"
        variant="outline"
        :disabled="submitting"
        @click="emit('back')"
      >
        {{ activeStep === 1 ? 'Batal' : 'Kembali' }}
      </Button>
      <Button
        v-if="activeStep < steps.length"
        type="button"
        @click="emit('next')"
      >
        Lanjut
      </Button>
      <Button
        v-else
        type="button"
        :disabled="submitting"
        @click="emit('submit')"
      >
        <Loader2
          v-if="submitting"
          class="size-4 animate-spin"
        />
        {{ submitting ? 'Menyimpan...' : submitLabel }}
      </Button>
    </template>
  </PageCard>
</template>
