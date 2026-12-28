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
import {
  JOURNAL_SOURCE_TYPE_LABELS,
  JOURNAL_STATUS_LABELS,
} from '../../shared/config'
import type {
  AccountItem,
  DateRangeValue,
  FundItem,
  JournalEntryItem,
} from '../../shared/types'

defineProps<{
  funds: FundItem[]
  accounts: AccountItem[]
}>()

const sourceType = defineModel<'ALL' | JournalEntryItem['sourceType']>(
  'sourceType',
  { required: true },
)
const status = defineModel<'ALL' | JournalEntryItem['status']>('status', {
  required: true,
})
const fundId = defineModel<string>('fundId', { required: true })
const accountId = defineModel<string>('accountId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const sourceId = useId()
const statusId = useId()
const fundSelectId = useId()
const accountSelectId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Sumber"
    :for="sourceId"
    floating
  >
    <Select v-model="sourceType">
      <SelectTrigger
        :id="sourceId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Sumber</SelectItem>
        <SelectItem
          v-for="(label, key) in JOURNAL_SOURCE_TYPE_LABELS"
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
          v-for="(label, key) in JOURNAL_STATUS_LABELS"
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
    label="Akun COA"
    :for="accountSelectId"
    floating
  >
    <Select v-model="accountId">
      <SelectTrigger
        :id="accountSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Akun</SelectItem>
        <SelectItem
          v-for="acc in accounts"
          :key="acc.id"
          :value="acc.id"
        >
          {{ acc.code }} - {{ acc.name }}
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
