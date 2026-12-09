<script setup lang="ts">
import { X } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
import {
  GATE_PASS_DIRECTION_LABELS,
  GATE_PASS_STATUS_LABELS,
} from '@/shared/labels'
import type { GatePassDirection, GatePassStatus } from '../types'

defineProps<{
  direction: GatePassDirection | 'ALL'
  status: GatePassStatus | 'ALL'
  classroomId: string
  semesterId: string
  passDate: string
  classrooms: readonly ClassroomRef[]
  semesters: readonly SemesterRef[]
  fullWidth?: boolean
}>()

const emit = defineEmits<{
  'update:direction': [value: GatePassDirection | 'ALL']
  'update:status': [value: GatePassStatus | 'ALL']
  'update:classroomId': [value: string]
  'update:semesterId': [value: string]
  'update:passDate': [value: string]
}>()

const directionOptions: readonly GatePassDirection[] = [
  'EXIT_RETURN',
  'EXIT_EARLY',
]

const statusOptions: readonly GatePassStatus[] = [
  'OUT',
  'RETURNED',
  'COMPLETED',
  'CANCELLED',
]

function onDirectionChange(val: AcceptableValue) {
  if (val === 'ALL' || val === 'EXIT_RETURN' || val === 'EXIT_EARLY') {
    emit('update:direction', val)
  }
}

function onStatusChange(val: AcceptableValue) {
  if (
    val === 'ALL' ||
    val === 'OUT' ||
    val === 'RETURNED' ||
    val === 'COMPLETED' ||
    val === 'CANCELLED'
  ) {
    emit('update:status', val)
  }
}

function onStringChange(
  val: AcceptableValue,
  event: 'update:classroomId' | 'update:semesterId',
) {
  if (typeof val !== 'string') return
  if (event === 'update:classroomId') emit('update:classroomId', val)
  else emit('update:semesterId', val)
}
</script>

<template>
  <Select
    :model-value="direction"
    @update:model-value="onDirectionChange"
  >
    <SelectTrigger
      aria-label="Filter jenis izin"
      :class="fullWidth ? 'w-full' : 'w-44'"
    >
      <SelectValue placeholder="Semua jenis" />
    </SelectTrigger>
    <SelectContent>
      <SelectItem value="ALL">Semua jenis izin</SelectItem>
      <SelectItem
        v-for="opt in directionOptions"
        :key="opt"
        :value="opt"
      >
        {{ GATE_PASS_DIRECTION_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

  <Select
    :model-value="status"
    @update:model-value="onStatusChange"
  >
    <SelectTrigger
      aria-label="Filter status izin"
      :class="fullWidth ? 'w-full' : 'w-36'"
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
        {{ GATE_PASS_STATUS_LABELS[opt] }}
      </SelectItem>
    </SelectContent>
  </Select>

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

  <div
    :class="
      fullWidth ? 'flex w-full items-center gap-1' : 'flex items-center gap-1'
    "
  >
    <div :class="fullWidth ? 'flex-1' : 'w-40'">
      <DatePicker
        :model-value="passDate"
        placeholder="Tanggal izin"
        allow-future-dates
        @update:model-value="emit('update:passDate', $event)"
      />
    </div>
    <Button
      v-if="passDate"
      type="button"
      variant="ghost"
      size="icon"
      aria-label="Hapus filter tanggal"
      @click="emit('update:passDate', '')"
    >
      <X class="size-4" />
    </Button>
  </div>
</template>
