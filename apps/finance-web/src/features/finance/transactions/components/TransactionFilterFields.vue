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
import {
  CASH_TRANSACTION_STATUS_LABELS,
  CATEGORY_DIRECTION_LABELS,
} from '../../shared/config'
import { isOperationalFund } from '../../shared/format'
import type {
  CashTransactionItem,
  DateRangeValue,
  FundItem,
} from '../../shared/types'

const props = defineProps<{
  funds: FundItem[]
  inline?: boolean
}>()

const operationalFunds = computed(() => props.funds.filter(isOperationalFund))

const direction = defineModel<'ALL' | CashTransactionItem['direction']>(
  'direction',
  { required: true },
)
const status = defineModel<'ALL' | CashTransactionItem['status']>('status', {
  required: true,
})
const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const dirId = useId()
const statusId = useId()
const fundSelectId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Arah"
    :for="dirId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select v-model="direction">
      <SelectTrigger
        :id="dirId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Arah</SelectItem>
        <SelectItem
          v-for="(label, key) in CATEGORY_DIRECTION_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status"
    :for="statusId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select v-model="status">
      <SelectTrigger
        :id="statusId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem
          v-for="(label, key) in CASH_TRANSACTION_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Pos Dana"
    :for="fundSelectId"
    :class="inline ? 'w-fit min-w-36' : undefined"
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
    :for="dateId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <DateRangePicker
      :id="dateId"
      v-model="dateRange"
    />
  </FloatingLabelField>
</template>
