<script setup lang="ts">
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type {
  AcademicYearRefItem,
  FeeTypeItem,
  SemesterRefItem,
} from '../../shared/types'

defineProps<{
  monthlyFeeTypes: FeeTypeItem[]
  academicYears: AcademicYearRefItem[]
  filteredSemesters: SemesterRefItem[]
  submitting?: boolean
}>()

const emit = defineEmits<{
  academicYearChange: [value: AcceptableValue]
}>()
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="feeTypeId"
    label="Jenis Biaya Bulanan (SPP)"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="bulk-spp-fee-type-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih jenis biaya bulanan" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="ft in monthlyFeeTypes"
          :key="ft.id"
          :value="ft.id"
        >
          {{ ft.name }} ({{ formatRupiah(ft.defaultAmount) }})
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value }"
    name="academicYearId"
    label="Tahun Ajaran"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="bulk-spp-academic-year-select"
      @update:model-value="emit('academicYearChange', $event)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih tahun ajaran" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem
          v-for="year in academicYears"
          :key="year.id"
          :value="year.id"
        >
          {{ year.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="semesterId"
    label="Semester (Opsional)"
  >
    <Select
      :model-value="typeof value === 'string' && value ? value : 'NONE'"
      :disabled="submitting"
      data-testid="bulk-spp-semester-select"
      @update:model-value="(val) => handleChange(val === 'NONE' ? '' : val)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Semua Semester</SelectItem>
        <SelectItem
          v-for="sem in filteredSemesters"
          :key="sem.id"
          :value="sem.id"
        >
          {{ sem.typeName ?? `Semester ${sem.sequence}` }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <div class="grid grid-cols-2 gap-3">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="periodMonth"
      label="Bulan"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="submitting"
        data-testid="bulk-spp-period-month-select"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="(name, idx) in MONTH_NAMES"
            :key="idx + 1"
            :value="String(idx + 1)"
          >
            {{ name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="periodYear"
      label="Tahun"
      required
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          :max-digits="4"
          :disabled="submitting"
          data-testid="bulk-spp-period-year-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="issueDate"
    label="Tanggal Terbit"
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="dueDate"
    label="Jatuh Tempo (Opsional)"
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
        data-testid="bulk-spp-due-date-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>
</template>
