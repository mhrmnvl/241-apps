<script setup lang="ts">
import { computed, useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ComboboxOption } from './AppCombobox.vue'

const props = defineProps<{
  label: string
  options: ComboboxOption[]
  placeholder?: string
  disabled?: boolean
}>()

const model = defineModel<string>({ required: true })

const EMPTY_OPTION = '__empty__'
const id = useId()

const selected = computed({
  get: () => {
    const hasEmptyOption = props.options.some((option) => !option.value)
    return model.value || (hasEmptyOption ? EMPTY_OPTION : '')
  },
  set: (value: string) => {
    model.value = value === EMPTY_OPTION ? '' : value
  },
})
</script>

<template>
  <FloatingLabelField
    :label="label"
    :for="id"
    class="w-fit min-w-40"
    floating
  >
    <Select
      v-model="selected"
      :disabled="disabled"
    >
      <SelectTrigger
        :id="id"
        class="w-full"
      >
        <SelectValue :placeholder="placeholder" />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="option in options"
          :key="option.value"
          :value="option.value || EMPTY_OPTION"
        >
          {{ option.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
