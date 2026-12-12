<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { BILLING_CYCLE_LABELS } from '../../shared/config'
import type { FeeTypeItem, FundItem } from '../../shared/types'

defineProps<{
  operationalFunds: FundItem[]
  inline?: boolean
}>()

const fundFilter = defineModel<string>('fundFilter', { required: true })
const cycleFilter = defineModel<'ALL' | FeeTypeItem['billingCycle']>(
  'cycleFilter',
  { required: true },
)
const statusFilter = defineModel<'ALL' | 'ACTIVE' | 'INACTIVE'>(
  'statusFilter',
  { required: true },
)

const fundFilterId = useId()
const cycleFilterId = useId()
const statusFilterId = useId()
</script>

<template>
  <FloatingLabelField
    label="Pos Dana"
    :for="fundFilterId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select v-model="fundFilter">
      <SelectTrigger
        :id="fundFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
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
    label="Siklus"
    :for="cycleFilterId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select v-model="cycleFilter">
      <SelectTrigger
        :id="cycleFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="(label, key) in BILLING_CYCLE_LABELS"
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
    :for="statusFilterId"
    :class="inline ? 'w-fit min-w-28' : undefined"
    floating
  >
    <Select v-model="statusFilter">
      <SelectTrigger
        :id="statusFilterId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="ACTIVE">Aktif</SelectItem>
        <SelectItem value="INACTIVE">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
