<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { EmployeeRef } from '@/features/counseling/references/types'
import {
  CASE_CATEGORY_LABELS,
  CASE_SOURCE_LABELS,
  CASE_STATUS_LABELS,
} from '@/shared/labels'
import type { CaseCategory, CaseSource, CaseStatus } from '../types'

defineProps<{
  employees: readonly EmployeeRef[]
  disabled?: boolean
}>()

const categoryOptions: readonly CaseCategory[] = [
  'PERSONAL',
  'SOCIAL',
  'LEARNING',
  'WORSHIP_MORAL',
  'DISCIPLINE',
  'CAREER',
]

const sourceOptions: readonly CaseSource[] = [
  'STUDENT_AFFAIRS',
  'COUNSELOR_INITIATIVE',
  'HOMEROOM_REFERRAL',
  'PARENT_REQUEST',
  'STUDENT_REQUEST',
]

const statusOptions: readonly CaseStatus[] = [
  'OPEN',
  'IN_PROGRESS',
  'MONITORING',
  'RESOLVED',
  'CLOSED',
]

function onCounselorChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  handleChange(next === 'NONE' ? '' : next)
}
</script>

<template>
  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="category"
      label="Bidang Kasus"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih bidang" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in categoryOptions"
            :key="opt"
            :value="opt"
          >
            {{ CASE_CATEGORY_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="source"
      label="Sumber Rujukan"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih sumber" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in sourceOptions"
            :key="opt"
            :value="opt"
          >
            {{ CASE_SOURCE_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="status"
      label="Status Kasus"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in statusOptions"
            :key="opt"
            :value="opt"
          >
            {{ CASE_STATUS_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="openedOn"
      label="Tanggal Buka"
      always-float
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="assignedCounselorUserId"
      label="Guru BK Penanggung Jawab"
      always-float
      class="sm:col-span-2"
    >
      <Select
        :model-value="typeof value === 'string' && value ? value : 'NONE'"
        :disabled="disabled"
        @update:model-value="onCounselorChange($event, handleChange)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih konselor" />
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
  </div>
</template>
