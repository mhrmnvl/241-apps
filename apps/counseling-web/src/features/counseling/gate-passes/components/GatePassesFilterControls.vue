<script setup lang="ts">
import { DatePicker, SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import type {
  ClassroomRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_STATUS_LABELS,
} from '@/shared/labels'
import type { GatePassDirection, GatePassStatus } from '../types'

defineProps<{
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
}>()

const direction = defineModel<GatePassDirection | 'ALL'>('direction', {
  required: true,
})
const status = defineModel<GatePassStatus | 'ALL'>('status', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const passDate = defineModel<string>('passDate', { required: true })

const directionOptions = filterOptions(
  'Semua jenis izin',
  GATE_PASS_DIRECTION_LABELS,
)
const statusOptions = filterOptions('Semua status', GATE_PASS_STATUS_LABELS)
</script>

<template>
  <SelectFilter
    v-model="direction"
    label="Jenis izin"
    :options="directionOptions"
  />

  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
  />

  <SelectFilter
    v-model="classroomId"
    label="Kelas"
    :options="[
      { value: 'ALL', label: 'Semua kelas' },
      ...classrooms.map((room) => ({ value: room.id, label: room.name })),
    ]"
  />

  <SelectFilter
    v-model="semesterId"
    label="Semester"
    :options="semesterFilterOptions(semesters)"
  />

  <FloatingLabelField
    label="Tanggal izin"
    floating
  >
    <DatePicker
      v-model="passDate"
      placeholder="Semua tanggal"
      allow-future-dates
    />
  </FloatingLabelField>
</template>
