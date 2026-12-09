<script setup lang="ts">
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type {
  ClassroomRef,
  SemesterRef,
} from '@/features/counseling/references/types'
import { ETHICS_SEVERITY_LABELS, INCIDENT_STATUS_LABELS } from '@/shared/labels'
import type { EthicsSeverity, IncidentKind, IncidentStatus } from '../types'

defineProps<{
  kind: IncidentKind
  classroomId: string
  semesterId: string
  severity: EthicsSeverity | 'ALL'
  status: IncidentStatus | 'ALL'
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:classroomId': [value: string]
  'update:semesterId': [value: string]
  'update:severity': [value: EthicsSeverity | 'ALL']
  'update:status': [value: IncidentStatus | 'ALL']
}>()

const severityOptions: readonly EthicsSeverity[] = [
  'LIGHT',
  'MODERATE',
  'SEVERE',
]

const statusOptions: readonly IncidentStatus[] = [
  'OPEN',
  'FOLLOW_UP',
  'RESOLVED',
]

function onStringChange(
  val: AcceptableValue,
  event: 'update:classroomId' | 'update:semesterId',
) {
  if (typeof val === 'string') {
    if (event === 'update:classroomId') emit('update:classroomId', val)
    else emit('update:semesterId', val)
  }
}

function onSeverityChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'LIGHT' ||
    val === 'MODERATE' ||
    val === 'SEVERE'
  ) {
    emit('update:severity', val)
  }
}

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'OPEN' ||
    val === 'FOLLOW_UP' ||
    val === 'RESOLVED'
  ) {
    emit('update:status', val)
  }
}
</script>

<template>
  <Select
    :model-value="classroomId"
    @update:model-value="onStringChange($event, 'update:classroomId')"
  >
    <SelectTrigger
      aria-label="Filter kelas"
      :class="fullWidth ? 'w-full' : 'w-36'"
    >
      <SelectValue placeholder="Semua kelas" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua kelas</SelectItem>
      <SelectItem
        v-for="room in classrooms"
        :key="room.id"
        :value="room.id"
      >
        {{ room.name }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="semesterId"
    @update:model-value="onStringChange($event, 'update:semesterId')"
  >
    <SelectTrigger
      aria-label="Filter semester"
      :class="fullWidth ? 'w-full' : 'w-44'"
    >
      <SelectValue placeholder="Semua semester" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua semester</SelectItem>
      <SelectItem
        v-for="sem in semesters"
        :key="sem.id"
        :value="sem.id"
      >
        {{ sem.name }}{{ sem.isActive ? ' (Aktif)' : '' }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    v-if="kind === 'VIOLATION'"
    :model-value="severity"
    @update:model-value="onSeverityChange"
  >
    <SelectTrigger
      aria-label="Filter tingkat pelanggaran"
      :class="fullWidth ? 'w-full' : 'w-36'"
    >
      <SelectValue placeholder="Semua tingkat" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua tingkat</SelectItem>
      <SelectItem
        v-for="opt in severityOptions"
        :key="opt"
        :value="opt"
      >
        {{ ETHICS_SEVERITY_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="status"
    @update:model-value="onStatusChange"
  >
    <SelectTrigger
      aria-label="Filter status insiden"
      :class="fullWidth ? 'w-full' : 'w-40'"
    >
      <SelectValue placeholder="Semua status" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua status</SelectItem>
      <SelectItem
        v-for="opt in statusOptions"
        :key="opt"
        :value="opt"
      >
        {{ INCIDENT_STATUS_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>
</template>
