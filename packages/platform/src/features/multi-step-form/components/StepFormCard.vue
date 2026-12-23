<script setup lang="ts">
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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex items-center gap-3">
          <BackButton
            :label="backLabel"
            @click="emit('leave')"
          />
          <CardTitle size="lg">{{ title }}</CardTitle>
        </div>
      </CardHeader>

      <div class="border-b px-6 py-4">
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
        <slot />
      </div>

      <div
        class="flex items-center justify-between border-t bg-background px-6 py-4"
      >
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
          {{ submitting ? 'Menyimpan...' : submitLabel }}
        </Button>
      </div>
    </Card>
  </div>
</template>
