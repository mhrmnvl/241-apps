<script setup lang="ts">
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  name: string
  label: string
  max?: number
  rows?: number
  disabled: boolean
  optional?: boolean
  type?: 'time'
}>()
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    :name="name"
    :label="label"
    :required="!optional"
    :always-float="Boolean(type)"
  >
    <FormControl>
      <Textarea
        v-if="rows"
        v-bind="componentField"
        :rows="rows"
        :maxlength="max"
        :disabled="disabled"
      />
      <Input
        v-else
        v-bind="componentField"
        :type="type"
        :maxlength="max"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
