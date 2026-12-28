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
import { TRANSFER_STATUS_LABELS } from '../../shared/config'
import type {
  CashAccountItem,
  DateRangeValue,
  FundItem,
} from '../../shared/types'

defineProps<{
  cashAccounts: CashAccountItem[]
  funds: FundItem[]
}>()

const status = defineModel<'ALL' | 'POSTED' | 'VOIDED'>('status', {
  required: true,
})
const cashAccountId = defineModel<string>('cashAccountId', {
  required: true,
})
const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const statusId = useId()
const cashId = useId()
const fundSelectId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Status"
    :for="statusId"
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
          v-for="(label, key) in TRANSFER_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Akun Kas"
    :for="cashId"
    floating
  >
    <Select v-model="cashAccountId">
      <SelectTrigger
        :id="cashId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Kas</SelectItem>
        <SelectItem
          v-for="ca in cashAccounts"
          :key="ca.id"
          :value="ca.id"
        >
          {{ ca.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Pos Dana"
    :for="fundSelectId"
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
          v-for="fund in funds"
          :key="fund.id"
          :value="fund.id"
        >
          {{ fund.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Tanggal"
    :for="dateId"
    floating
  >
    <DateRangePicker
      :id="dateId"
      v-model="dateRange"
    />
  </FloatingLabelField>
</template>
