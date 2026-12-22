<script setup lang="ts">
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { useId } from 'vue'
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Label } from '@mts241alikhlash/ui/label'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcademicYearRefItem, SemesterRefItem } from '../../shared/types'

defineProps<{
  mode: 'FEE_TYPE' | 'FEE_PACKAGE'
  periodMonth: string
  dueDate: string
  isOpeningBalance: boolean
  academicYears: AcademicYearRefItem[]
  semesterOptions: SemesterRefItem[]
  submitting?: boolean
}>()

const emit = defineEmits<{
  academicYearChange: [value: AcceptableValue]
  clearDueDate: []
  'update:isOpeningBalance': [value: boolean]
}>()

const openingBalanceId = useId()
</script>

<template>
  <FloatingField
    v-slot="{ value }"
    name="academicYearId"
    label="Tahun Ajaran"
    required
  >
    <Select
      :model-value="typeof value === 'string' ? value : ''"
      :disabled="submitting"
      data-testid="issue-academic-year-select"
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
      data-testid="issue-semester-select"
      @update:model-value="(val) => handleChange(val === 'NONE' ? '' : val)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Tanpa Semester</SelectItem>
        <SelectItem
          v-for="sem in semesterOptions"
          :key="sem.id"
          :value="sem.id"
        >
          {{ sem.typeName ?? `Semester ${sem.sequence}` }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <FloatingField
    v-if="mode === 'FEE_TYPE'"
    v-slot="{ value, handleChange }"
    name="periodMonth"
    label="Bulan Periode (Opsional)"
  >
    <Select
      :model-value="typeof value === 'string' ? value : 'NONE'"
      :disabled="submitting"
      data-testid="issue-period-month-select"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Tanpa Periode Bulanan</SelectItem>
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
    v-if="mode === 'FEE_TYPE' && periodMonth !== 'NONE'"
    v-slot="{ value, handleChange }"
    name="periodYear"
    label="Tahun Periode"
    always-float
  >
    <FormControl>
      <FormattedNumberInput
        :model-value="value"
        numeric
        :max-digits="4"
        :disabled="submitting"
        data-testid="issue-period-year-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="issueDate"
    label="Tanggal Terbit"
    required
    always-float
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="submitting"
        data-testid="issue-date-input"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <div class="space-y-1.5">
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
          data-testid="issue-due-date-input"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
    <Button
      v-if="dueDate"
      type="button"
      variant="ghost"
      size="xs"
      :disabled="submitting"
      @click="emit('clearDueDate')"
    >
      Hapus Jatuh Tempo
    </Button>
  </div>

  <div class="space-y-2 sm:col-span-2">
    <div class="flex items-start gap-2 rounded-md border px-3 py-2">
      <Checkbox
        :id="openingBalanceId"
        :model-value="isOpeningBalance"
        :disabled="submitting"
        data-testid="issue-opening-balance-checkbox"
        @update:model-value="
          (val) => emit('update:isOpeningBalance', Boolean(val))
        "
      />
      <div class="space-y-0.5">
        <Label :for="openingBalanceId">
          Catat sebagai Saldo Awal Piutang (Tunggakan Periode Lalu)
        </Label>
        <p class="text-control text-muted-foreground">
          Gunakan opsi ini hanya untuk migrasi tunggakan historis.
        </p>
      </div>
    </div>

    <Alert
      v-if="isOpeningBalance"
      data-testid="opening-balance-note"
    >
      <AlertDescription>
        Saldo awal piutang akan mengkredit Akun Aset Neto (3101 Tidak Terikat /
        3201 Terikat), bukan akun Pendapatan, dan tidak menerapkan keringanan
        otomatis.
      </AlertDescription>
    </Alert>
  </div>
</template>
