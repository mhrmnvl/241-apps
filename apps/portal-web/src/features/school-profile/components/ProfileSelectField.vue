<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

const props = defineProps<{
  name: string
  label: string
  options: readonly { value: string | number; label: string }[]
  disabled: boolean
  optional?: boolean
}>()

function valueOf(choice: string) {
  return props.options.find(({ value }) => String(value) === choice)?.value
}
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    :name="name"
    :label="label"
    :required="!optional"
  >
    <Select
      :model-value="String(value ?? '')"
      :disabled="disabled"
      @update:model-value="handleChange(valueOf(String($event)))"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="option in options"
          :key="option.value"
          :value="String(option.value)"
        >
          {{ option.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
