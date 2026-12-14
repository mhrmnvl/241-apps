<script setup lang="ts">
import { useId } from 'vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { DateRangeValue, FundItem } from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import SemesterPresetField from './SemesterPresetField.vue'

defineProps<{
  funds: FundItem[]
  semesterPresets?: SemesterPresetOption[]
  inline?: boolean
}>()

const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const fundSelectId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Pos Dana"
    :for="fundSelectId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <Select v-model="fundId">
      <SelectTrigger
        :id="fundSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Pos Dana</SelectItem>
        <SelectItem
          v-for="fund in funds"
          :key="fund.id"
          :value="fund.id"
        >
          {{ fund.code }} - {{ fund.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    :label="inline ? 'Tanggal' : 'Rentang Tanggal'"
    :for="dateId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <DateRangePicker
      :id="dateId"
      v-model="dateRange"
    />
  </FloatingLabelField>

  <SemesterPresetField
    v-if="semesterPresets?.length"
    v-model:date-range="dateRange"
    :presets="semesterPresets"
    :inline="inline"
  />
</template>
