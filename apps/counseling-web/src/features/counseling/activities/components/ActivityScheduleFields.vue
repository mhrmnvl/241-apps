<script setup lang="ts">
import { DatePicker, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { EmployeeRef } from '@/features/counseling/references/types'

defineProps<{
  employees: readonly EmployeeRef[]
  disabled?: boolean
}>()

function onPicChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  handleChange(next === 'NONE' ? '' : next)
}
</script>

<template>
  <FloatingField
    v-slot="{ value, handleChange }"
    name="startDate"
    label="Tanggal Mulai"
    always-float
    required
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="disabled"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="endDate"
    label="Tanggal Selesai"
    always-float
    required
  >
    <FormControl>
      <DatePicker
        :model-value="typeof value === 'string' ? value : ''"
        allow-future-dates
        :disabled="disabled"
        @update:model-value="handleChange"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="location"
    label="Lokasi Kegiatan"
  >
    <FormControl>
      <Input
        v-bind="componentField"
        maxlength="200"
        placeholder="Contoh: Aula Madrasah / Cipanas"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="participantCount"
    label="Perkiraan Jumlah Peserta"
    always-float
  >
    <FormControl>
      <FormattedNumberInput
        :model-value="typeof value === 'string' ? value : ''"
        thousands
        suffix=" peserta"
        :disabled="disabled"
        @update:model-value="handleChange(String($event ?? ''))"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="picUserId"
    label="Penanggung Jawab (PIC)"
    always-float
    class="sm:col-span-2"
  >
    <Select
      :model-value="typeof value === 'string' && value ? value : 'NONE'"
      :disabled="disabled"
      @update:model-value="onPicChange($event, handleChange)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih penanggung jawab" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Belum ditentukan</SelectItem>
        <SelectItem
          v-for="emp in employees"
          :key="emp.userId"
          :value="emp.userId"
        >
          {{ emp.fullName ?? emp.nip ?? emp.userId }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>
</template>
