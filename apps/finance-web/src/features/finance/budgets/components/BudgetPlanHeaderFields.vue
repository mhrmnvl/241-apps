<script setup lang="ts">
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcademicYearRefItem } from '../../shared/types'

defineProps<{
  academicYears: AcademicYearRefItem[]
  isEditing: boolean
  submitting: boolean
}>()

const academicYearId = defineModel<string>('academicYearId', { required: true })
const name = defineModel<string>('name', { required: true })
const startDate = defineModel<string>('startDate', { required: true })
const endDate = defineModel<string>('endDate', { required: true })

const yearSelectId = useId()
const nameInputId = useId()
const startDateId = useId()
const endDateId = useId()
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingLabelField
      label="Tahun Ajaran"
      :for="yearSelectId"
      required
      floating
    >
      <Select
        v-model="academicYearId"
        :disabled="submitting || isEditing"
        data-testid="budget-academic-year-select"
      >
        <SelectTrigger
          :id="yearSelectId"
          class="w-full"
        >
          <SelectValue placeholder="Pilih tahun ajaran..." />
        </SelectTrigger>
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
    </FloatingLabelField>

    <FloatingLabelField
      label="Nama Rencana Anggaran"
      :for="nameInputId"
      :floating="Boolean(name)"
      required
    >
      <Input
        :id="nameInputId"
        v-model="name"
        name="name"
        placeholder="Contoh: RAPBM 2026/2027"
        :disabled="submitting"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Tanggal Mulai"
      :for="startDateId"
      required
      floating
    >
      <DatePicker
        :id="startDateId"
        v-model="startDate"
        allow-future-dates
        :disabled="submitting"
        data-testid="budget-start-date-input"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Tanggal Selesai"
      :for="endDateId"
      required
      floating
    >
      <DatePicker
        :id="endDateId"
        v-model="endDate"
        allow-future-dates
        :disabled="submitting"
        data-testid="budget-end-date-input"
      />
    </FloatingLabelField>
  </div>
</template>
