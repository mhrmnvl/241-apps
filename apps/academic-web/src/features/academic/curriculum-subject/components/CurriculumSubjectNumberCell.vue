<script setup lang="ts">
import { useId } from 'vue'
import { Input } from '@mts241alikhlash/ui/input'

const { label, value, min, max, error, disabled } = defineProps<{
  label: string
  value: string | number
  min: number
  max: number
  error?: string | undefined
  disabled: boolean
}>()

const emit = defineEmits<{ edit: [input: string] }>()
const errorId = useId()
</script>

<template>
  <Input
    type="number"
    class="w-20"
    :model-value="value"
    :min="min"
    :max="max"
    :aria-label="label"
    :aria-invalid="error ? true : undefined"
    :aria-describedby="error ? errorId : undefined"
    :disabled="disabled"
    @update:model-value="emit('edit', String($event))"
    @keydown.enter.prevent
  />
  <p
    v-if="error"
    :id="errorId"
    class="mt-1 text-xs text-destructive"
  >
    {{ error }}
  </p>
</template>
