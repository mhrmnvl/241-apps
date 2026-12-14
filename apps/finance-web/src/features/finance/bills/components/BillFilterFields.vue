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
import { BILL_STATUS_LABELS } from '../../shared/config'
import { isOperationalFund } from '../../shared/format'
import type {
  AcademicYearRefItem,
  FundItem,
  GradeRefItem,
  StudentBillItem,
} from '../../shared/types'

const props = defineProps<{
  funds: FundItem[]
  academicYears: AcademicYearRefItem[]
  grades?: GradeRefItem[]
  inline?: boolean
}>()

const operationalFunds = computed(() => props.funds.filter(isOperationalFund))

const fundId = defineModel<string>('fundId', { required: true })
const academicYearId = defineModel<string>('academicYearId', { required: true })
const gradeId = defineModel<string>('gradeId', { default: 'ALL' })
const status = defineModel<'ALL' | StudentBillItem['status']>('status', {
  required: true,
})
const overdueOnly = defineModel<'ALL' | 'OVERDUE'>('overdueOnly', {
  required: true,
})
const openingBalance = defineModel<'ALL' | 'OPENING' | 'REGULAR'>(
  'openingBalance',
  { required: true },
)

const fundSelectId = useId()
const yearSelectId = useId()
const gradeSelectId = useId()
const statusSelectId = useId()
const overdueSelectId = useId()
const openingSelectId = useId()
</script>

<template>
  <FloatingLabelField
    label="Pos Dana"
    :for="fundSelectId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="fundId"
      data-testid="filter-fund-select"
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
      data-testid="filter-academic-year-select"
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

  <FloatingLabelField
    v-if="grades && grades.length > 0"
    label="Tingkat / Kelas"
    :for="gradeSelectId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="gradeId"
      data-testid="filter-grade-select"
    >
      <SelectTrigger
        :id="gradeSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="grade in grades"
          :key="grade.id"
          :value="grade.id"
        >
          {{ grade.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status"
    :for="statusSelectId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="status"
      data-testid="filter-status-select"
    >
      <SelectTrigger
        :id="statusSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Status</SelectItem>
        <SelectItem
          v-for="(label, key) in BILL_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Tunggakan"
    :for="overdueSelectId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="overdueOnly"
      data-testid="filter-overdue-select"
    >
      <SelectTrigger
        :id="overdueSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Jatuh Tempo</SelectItem>
        <SelectItem value="OVERDUE">Lewat Jatuh Tempo</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Jenis Tagihan"
    :for="openingSelectId"
    :class="inline ? 'w-fit min-w-32' : undefined"
    floating
  >
    <Select
      v-model="openingBalance"
      data-testid="filter-opening-balance-select"
    >
      <SelectTrigger
        :id="openingSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Jenis</SelectItem>
        <SelectItem value="REGULAR">Tagihan Reguler</SelectItem>
        <SelectItem value="OPENING">Saldo Awal</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
