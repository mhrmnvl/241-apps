<script setup lang="ts">
import { computed, useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { DateRangeValue } from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'

const props = defineProps<{
  presets: SemesterPresetOption[]
  dateRange?: DateRangeValue
  asOfDate?: string
  inline?: boolean
}>()

const emit = defineEmits<{
  'update:dateRange': [value: DateRangeValue]
  'update:asOfDate': [value: string]
}>()

const selectId = useId()

const selectedId = computed(() => {
  if (props.dateRange) {
    const match = props.presets.find(
      (preset) =>
        preset.startDate === props.dateRange?.start &&
        preset.endDate === props.dateRange?.end,
    )
    return match?.id ?? 'CUSTOM'
  }
  if (props.asOfDate) {
    const match = props.presets.find(
      (preset) => preset.endDate === props.asOfDate,
    )
    return match?.id ?? 'CUSTOM'
  }
  return 'CUSTOM'
})

function handleSelect(value: AcceptableValue) {
  if (typeof value !== 'string' || value === 'CUSTOM') return
  const preset = props.presets.find((item) => item.id === value)
  if (!preset) return
  if (props.dateRange) {
    emit('update:dateRange', {
      start: preset.startDate,
      end: preset.endDate,
    })
  }
  if (props.asOfDate !== undefined) {
    emit('update:asOfDate', preset.endDate)
  }
}
</script>

<template>
  <FloatingLabelField
    v-if="presets.length > 0"
    label="Preset Semester"
    :for="selectId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    data-testid="semester-preset-field"
    floating
  >
    <Select
      :model-value="selectedId"
      @update:model-value="handleSelect"
    >
      <SelectTrigger
        :id="selectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="CUSTOM">Periode Kustom</SelectItem>
        <SelectItem
          v-for="preset in presets"
          :key="preset.id"
          :value="preset.id"
        >
          {{ preset.label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
