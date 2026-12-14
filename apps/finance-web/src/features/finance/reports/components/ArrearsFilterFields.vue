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
import { PAYER_KIND_LABELS } from '../../shared/config'
import { isOperationalFund } from '../../shared/format'
import type {
  AcademicYearRefItem,
  ArrearsPayerItem,
  ArrearsStudentStatus,
  FundItem,
} from '../../shared/types'
import ArrearsSecondaryFilterFields from './ArrearsSecondaryFilterFields.vue'

const props = defineProps<{
  funds: FundItem[]
  academicYears: AcademicYearRefItem[]
  gradeOptions?: string[]
  inline?: boolean
}>()

const operationalFunds = computed(() => props.funds.filter(isOperationalFund))

const payerKind = defineModel<'ALL' | ArrearsPayerItem['payerKind']>(
  'payerKind',
  { required: true },
)
const fundId = defineModel<string>('fundId', { required: true })
const academicYearId = defineModel<string>('academicYearId', { required: true })
const overdueOnly = defineModel<'ALL' | 'OVERDUE'>('overdueOnly', {
  required: true,
})
const gradeName = defineModel<string>('gradeName', { default: 'ALL' })
const studentStatus = defineModel<'ALL' | ArrearsStudentStatus>(
  'studentStatus',
  { default: 'ALL' },
)
const asOfDate = defineModel<string>('asOfDate', { required: true })

const payerKindId = useId()
const fundSelectId = useId()
const yearSelectId = useId()
</script>

<template>
  <FloatingLabelField
    label="Kategori"
    :for="payerKindId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="payerKind"
      data-testid="arrears-payer-kind-filter"
    >
      <SelectTrigger
        :id="payerKindId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Pembayar</SelectItem>
        <SelectItem
          v-for="(label, key) in PAYER_KIND_LABELS"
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
    <Select
      v-model="fundId"
      data-testid="arrears-fund-filter"
    >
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
    label="Tahun Ajaran"
    :for="yearSelectId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="academicYearId"
      data-testid="arrears-year-filter"
    >
      <SelectTrigger
        :id="yearSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Tahun</SelectItem>
        <SelectItem
          v-for="year in academicYears"
          :key="year.id"
          :value="year.id"
        >
          {{ year.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <ArrearsSecondaryFilterFields
    v-model:overdue-only="overdueOnly"
    v-model:grade-name="gradeName"
    v-model:student-status="studentStatus"
    v-model:as-of-date="asOfDate"
    :grade-options="gradeOptions"
    :inline="inline"
  />
</template>
