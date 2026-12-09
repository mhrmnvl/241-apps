<script setup lang="ts">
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
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type {
  EmployeeRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import {
  ACTIVITY_CATEGORY_LABELS,
  ACTIVITY_STATUS_LABELS,
} from '@/shared/labels'
import type { ActivityCategory, ActivityStatus } from '../types'
import ActivityScheduleFields from './ActivityScheduleFields.vue'

defineProps<{
  semesters: readonly SemesterRef[]
  employees: readonly EmployeeRef[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  semesterSelected: [semesterId: string]
}>()

const categoryOptions: readonly ActivityCategory[] = [
  'LDKS',
  'MABIT',
  'MATSAMA',
  'TAHFIDZ',
  'COMPETITION',
  'SOCIAL',
  'OTHER',
]

const statusOptions: readonly ActivityStatus[] = [
  'PLANNED',
  'ONGOING',
  'COMPLETED',
  'ARCHIVED',
]

function onSemesterChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  const resolved = next === 'NONE' ? '' : next
  handleChange(resolved)
  emit('semesterSelected', resolved)
}
</script>

<template>
  <FloatingField
    v-slot="{ componentField }"
    name="title"
    label="Judul Kegiatan"
    required
  >
    <FormControl>
      <Input
        v-bind="componentField"
        maxlength="200"
        placeholder="Contoh: LDKS Pengurus OSIS 2026"
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="category"
      label="Kategori Kegiatan"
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
            <SelectValue placeholder="Pilih kategori" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in categoryOptions"
            :key="opt"
            :value="opt"
          >
            {{ ACTIVITY_CATEGORY_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="status"
      label="Status Kegiatan"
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
            {{ ACTIVITY_STATUS_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="semesterId"
      label="Semester"
      always-float
    >
      <Select
        :model-value="typeof value === 'string' && value ? value : 'NONE'"
        :disabled="disabled"
        @update:model-value="onSemesterChange($event, handleChange)"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih semester" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="NONE">Tidak terikat semester</SelectItem>
          <SelectItem
            v-for="sem in semesters"
            :key="sem.id"
            :value="sem.id"
          >
            {{ sem.name }}{{ sem.isActive ? ' (Aktif)' : '' }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="academicYearLabel"
      label="Label Tahun Ajaran"
    >
      <FormControl>
        <Input
          v-bind="componentField"
          maxlength="30"
          placeholder="Contoh: 2026/2027"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>

    <ActivityScheduleFields
      :employees="employees"
      :disabled="disabled"
    />
  </div>

  <FloatingField
    v-slot="{ componentField }"
    name="summary"
    label="Ringkasan Kegiatan"
  >
    <FormControl>
      <Textarea
        v-bind="componentField"
        rows="3"
        placeholder="Catatan ringkas tujuan, agenda utama, atau evaluasi kegiatan..."
        :disabled="disabled"
      />
    </FormControl>
  </FloatingField>
</template>
