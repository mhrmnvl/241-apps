<script setup lang="ts">
import { DateRangePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { AcademicYearDto } from '../../shared/types'

defineProps<{
  academicYears: AcademicYearDto[]
  isEdit: boolean
  isSaving: boolean
  startDate: string
  endDate: string
}>()

const emit = defineEmits<{
  'update:range': [range: { start?: string; end?: string }]
}>()

function toStr(val: string | number | null | undefined): string {
  return val == null ? '' : String(val)
}
</script>

<template>
  <AdmissionField
    v-slot="{ componentField }"
    name="code"
    label="Kode"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="isSaving"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="name"
    label="Nama Gelombang"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        :disabled="isSaving"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, handleChange }"
    name="academicYearId"
    label="Tahun Ajaran"
    required
  >
    <Select
      :model-value="toStr(value)"
      :disabled="isSaving || isEdit"
      @update:model-value="handleChange"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue />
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
  </AdmissionField>

  <AdmissionField
    name="startDate"
    label="Rentang Tanggal"
    required
    always-float
  >
    <FormControl>
      <DateRangePicker
        aria-label="Rentang Tanggal"
        :model-value="{ start: startDate, end: endDate }"
        :disabled="isSaving"
        @update:model-value="emit('update:range', $event)"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, setValue }"
    name="quota"
    label="Kuota"
    required
  >
    <FormControl>
      <FormattedNumberInput
        name="quota"
        :model-value="toStr(value)"
        suffix=" orang"
        :max-digits="5"
        :disabled="isSaving"
        @update:model-value="setValue"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ value, setValue }"
    name="registrationFee"
    label="Biaya Pendaftaran"
    required
  >
    <FormControl>
      <FormattedNumberInput
        name="registrationFee"
        :model-value="toStr(value)"
        prefix="Rp. "
        suffix=",-"
        thousands
        numeric
        :disabled="isSaving"
        @update:model-value="setValue"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ componentField }"
    name="description"
    label="Ketentuan Khusus"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        class="min-h-20"
        :disabled="isSaving"
      />
    </FormControl>
  </AdmissionField>

  <AdmissionField
    v-slot="{ rawValue, handleChange }"
    name="isActive"
    label="Status"
    hide-label
  >
    <div class="flex min-h-9 items-center gap-2">
      <FormControl>
        <Checkbox
          :model-value="rawValue === true"
          :disabled="isSaving"
          aria-label="Aktifkan gelombang"
          @update:model-value="handleChange($event === true)"
        />
      </FormControl>
      <span class="text-control font-medium">Aktifkan</span>
    </div>
  </AdmissionField>
</template>
