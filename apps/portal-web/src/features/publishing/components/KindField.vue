<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

defineProps<{
  options: readonly { value: string; label: string }[]
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="kind"
    label="Jenis"
    required
  >
    <Select v-bind="componentField">
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="option in options"
          :key="option.value"
          :value="option.value"
        >
          {{ option.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
