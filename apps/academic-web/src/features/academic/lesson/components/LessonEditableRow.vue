<script setup lang="ts">
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { TableCell, TableRow } from '@mts241alikhlash/ui/table'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type {
  BatchScheduleLesson,
  LessonEditorSubject,
  LessonEditorTimeSlot,
} from '../types'

const props = defineProps<{
  rowIndex: number
  row?: BatchScheduleLesson
  availableSlots: LessonEditorTimeSlot[]
  subjects: LessonEditorSubject[]
  canUpdate: boolean
  saving: boolean
}>()

const selected = computed(() =>
  props.subjects.find(
    (s) => s.assignmentId === props.row?.teachingAssignmentId,
  ),
)

const emit = defineEmits<{
  update: [patch: Partial<BatchScheduleLesson>]
  remove: []
}>()

function choose(value: AcceptableValue) {
  const assignment = props.subjects.find(
    (s) => s.assigned && s.assignmentId === value,
  )
  if (assignment)
    emit('update', {
      subjectId: assignment.id,
      teachingAssignmentId: assignment.assignmentId,
    })
}

function asString(value: AcceptableValue): string {
  return typeof value === 'string' ? value : ''
}
</script>

<template>
  <TableRow>
    <TableCell class="px-4 text-center text-sm">
      {{ rowIndex + 1 }}
    </TableCell>
    <TableCell class="px-2 py-3">
      <Select
        :model-value="row?.timeSlotId ?? ''"
        :disabled="!canUpdate || saving"
        @update:model-value="
          (val) => emit('update', { timeSlotId: asString(val) })
        "
      >
        <SelectTrigger
          class="w-full bg-background"
          aria-label="Pilih Jam Pelajaran"
        >
          <SelectValue placeholder="Pilih Jam..." />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="ts in availableSlots"
            :key="ts.id"
            :value="ts.id"
          >
            {{ formatEntityName(ts.name) }} ({{ formatTime(ts.startTime) }}–{{
              formatTime(ts.endTime)
            }})
          </SelectItem>
        </SelectContent>
      </Select>
    </TableCell>
    <TableCell class="px-2 py-3">
      <Select
        :model-value="row?.teachingAssignmentId ?? ''"
        :disabled="!canUpdate || saving"
        @update:model-value="choose"
      >
        <SelectTrigger
          class="w-full bg-background"
          aria-label="Pilih Mata Pelajaran"
        >
          <SelectValue placeholder="Pilih Mata Pelajaran...">{{
            selected?.name
          }}</SelectValue>
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="sbj in subjects.filter((s) => s.assigned)"
            :key="sbj.assignmentId"
            :value="sbj.assignmentId"
          >
            {{ formatEntityName(sbj.name) }} · {{ sbj.teacher }}
          </SelectItem>
        </SelectContent>
      </Select>
    </TableCell>
    <TableCell>{{ selected?.teacher ?? '-' }}</TableCell>
    <TableCell
      v-if="canUpdate"
      class="py-3 pr-4 text-right"
    >
      <Button
        type="button"
        variant="ghost"
        size="icon"
        aria-label="Hapus baris"
        class="text-destructive hover:bg-destructive-soft hover:text-destructive"
        :disabled="saving"
        @click="emit('remove')"
      >
        <Trash2 class="size-4" />
      </Button>
    </TableCell>
  </TableRow>
</template>
