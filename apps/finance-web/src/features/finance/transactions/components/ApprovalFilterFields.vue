<script setup lang="ts">
import { computed, useId } from 'vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { isOperationalFund } from '../../shared/format'
import type { DateRangeValue, FundItem } from '../../shared/types'

const props = defineProps<{
  funds: FundItem[]
  inline?: boolean
}>()

const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const operationalFunds = computed(() => props.funds.filter(isOperationalFund))

const fundFilterId = useId()
const dateFilterId = useId()
</script>

<template>
  <FloatingLabelField
    label="Pos Dana"
    :for="fundFilterId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select v-model="fundId">
      <SelectTrigger
        :id="fundFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Pos</SelectItem>
        <SelectItem
          v-for="fund in operationalFunds"
          :key="fund.id"
          :value="fund.id"
        >
          {{ fund.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    :label="inline ? 'Tanggal' : 'Rentang Tanggal'"
    :for="dateFilterId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <DateRangePicker
      :id="dateFilterId"
      v-model="dateRange"
    />
  </FloatingLabelField>
</template>
