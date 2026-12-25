<script setup lang="ts" generic="T extends string">
import { computed, useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'

const props = defineProps<{
  label: string
  options: readonly { value: T; label: string }[]
  placeholder?: string
  disabled?: boolean
}>()

const model = defineModel<T>({ required: true })

const EMPTY_OPTION = '__empty__'
const id = useId()

const selected = computed({
  get: () => {
    const hasEmptyOption = props.options.some((option) => !option.value)
    return model.value || (hasEmptyOption ? EMPTY_OPTION : '')
  },
  set: (value: string) => {
    const chosen = value === EMPTY_OPTION ? '' : value
    const option = props.options.find((item) => item.value === chosen)
    if (option) model.value = option.value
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
