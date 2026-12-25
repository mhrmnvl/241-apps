<script setup lang="ts">
import { SelectFilter, filterOptions } from '@mts241alikhlash/ui'
import { semesterFilterOptions } from '@/features/counseling/references/semesterFilterOptions'
import type {
  ClassroomRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import { ETHICS_SEVERITY_LABELS, INCIDENT_STATUS_LABELS } from '@/shared/labels'
import type { EthicsSeverity, IncidentKind, IncidentStatus } from '../types'

defineProps<{
  kind: IncidentKind
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const classroomId = defineModel<string>('classroomId', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const severity = defineModel<EthicsSeverity | 'ALL'>('severity', {
  required: true,
})
const status = defineModel<IncidentStatus | 'ALL'>('status', { required: true })

const severityOptions = filterOptions('Semua tingkat', ETHICS_SEVERITY_LABELS)
const statusOptions = filterOptions('Semua status', INCIDENT_STATUS_LABELS)
</script>

<template>
  <SelectFilter
    v-model="classroomId"
    label="Kelas"
    :options="[
      { value: 'ALL', label: 'Semua kelas' },
      ...classrooms.map((room) => ({ value: room.id, label: room.name })),
    ]"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="semesterId"
    label="Semester"
    :options="semesterFilterOptions(semesters)"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-if="kind === 'VIOLATION'"
    v-model="severity"
    label="Tingkat"
    :options="severityOptions"
    :class="fullWidth && 'w-full'"
  />

  <SelectFilter
    v-model="status"
    label="Status"
    :options="statusOptions"
    :class="fullWidth && 'w-full'"
  />
</template>
