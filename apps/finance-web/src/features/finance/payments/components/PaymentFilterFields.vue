<script setup lang="ts">
import { computed, useId } from 'vue'
import { AppCombobox, DateRangePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { PAYMENT_STATUS_LABELS } from '../../shared/config'
import type {
  ApplicantRefItem,
  CashAccountItem,
  DateRangeValue,
  GradeRefItem,
  StudentPaymentItem,
  StudentRefItem,
} from '../../shared/types'

const props = defineProps<{
  cashAccounts: CashAccountItem[]
  students: StudentRefItem[]
  applicants: ApplicantRefItem[]
  grades?: GradeRefItem[]
  inline?: boolean
}>()

const payerUserId = defineModel<string>('payerUserId', { required: true })
const gradeId = defineModel<string>('gradeId', { default: 'ALL' })
const cashAccountId = defineModel<string>('cashAccountId', { required: true })
const status = defineModel<'ALL' | StudentPaymentItem['status']>('status', {
  required: true,
})
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const payerOptions = computed(() => {
  const seen = new Set<string>()
  const options: { value: string; label: string }[] = [
    { value: 'ALL', label: 'Semua Pembayar' },
  ]
  for (const student of props.students) {
    if (seen.has(student.userId)) continue
    seen.add(student.userId)
    options.push({
      value: student.userId,
      label: `${student.fullName?.trim() || student.nis} (${student.nis})`,
    })
  }
  for (const applicant of props.applicants) {
    if (seen.has(applicant.userId)) continue
    seen.add(applicant.userId)
    options.push({
      value: applicant.userId,
      label: `${applicant.fullName} (${applicant.registrationNumber})`,
    })
  }
  return options
})

function handlePayerFilterChange(next: string | null | undefined) {
  payerUserId.value = next || 'ALL'
}

const payerSelectId = useId()
const gradeSelectId = useId()
const cashAccountSelectId = useId()
const statusSelectId = useId()
const dateId = useId()
</script>

<template>
  <FloatingLabelField
    label="Pembayar"
    :for="payerSelectId"
    :class="inline ? 'w-fit min-w-44' : undefined"
    floating
  >
    <AppCombobox
      :id="payerSelectId"
      :model-value="payerUserId"
      :options="payerOptions"
      placeholder="Semua Pembayar"
      data-testid="filter-payer-select"
      @update:model-value="handlePayerFilterChange"
    />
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
    label="Akun Kas"
    :for="cashAccountSelectId"
    :class="inline ? 'w-fit min-w-36' : undefined"
    floating
  >
    <Select
      v-model="cashAccountId"
      data-testid="filter-cash-account-select"
    >
      <SelectTrigger
        :id="cashAccountSelectId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua Akun Kas</SelectItem>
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
          v-for="(label, key) in PAYMENT_STATUS_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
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
