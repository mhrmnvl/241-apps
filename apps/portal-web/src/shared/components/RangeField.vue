<script setup lang="ts">
import { Slider } from '@mts241alikhlash/ui/slider'

withDefaults(
  defineProps<{
    label: string
    min: number
    max: number
    step?: number
    valueText?: string
  }>(),
  { step: 1, valueText: undefined },
)

const emit = defineEmits<{ commit: [] }>()
const model = defineModel<number>({ required: true })
</script>

<template>
  <div class="grid w-full max-w-md gap-1.5">
    <span
      class="text-control font-semibold"
      aria-hidden="true"
      >{{ label }}</span
    >
    <Slider
      class="py-3"
      :model-value="[model]"
      :min="min"
      :max="max"
      :step="step"
      :label="label"
      :value-text="valueText"
      @update:model-value="model = $event?.[0] ?? model"
      @value-commit="emit('commit')"
    />
  </div>
</template>
