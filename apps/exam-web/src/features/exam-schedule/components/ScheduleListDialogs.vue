<script setup lang="ts">
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import type { ExamCategory } from '@/features/exam-shared/examType'
import type { ExamSchedule } from '../types'
import { NO_PERIOD } from '../utils/groupSchedules'
import AccessCodeDialog from './AccessCodeDialog.vue'
import MakeupDialog from './MakeupDialog.vue'
import MakeupParticipantsDialog from './MakeupParticipantsDialog.vue'
import ScheduleFormDialog from './ScheduleFormDialog.vue'

defineProps<{
  formOpen: boolean
  editing: ExamSchedule | null
  category?: ExamCategory
  hasPeriods: boolean
  periodId: string | null
  dayId: string | null
  level: 'period' | 'day' | 'schedule'
  accessTarget: ExamSchedule | null
  makeupTarget: ExamSchedule | null
  participantsTarget: ExamSchedule | null
  cancelTarget: ExamSchedule | null
  cancelling: boolean
  subjectName: (schedule: ExamSchedule) => string
}>()

const emit = defineEmits<{
  'update:formOpen': [value: boolean]
  'update:accessTarget': [value: ExamSchedule | null]
  'update:makeupTarget': [value: ExamSchedule | null]
  'update:participantsTarget': [value: ExamSchedule | null]
  'update:cancelTarget': [value: ExamSchedule | null]
  refresh: []
  confirmCancel: []
}>()
</script>

<template>
  <ScheduleFormDialog
    v-if="formOpen"
    :open="formOpen"
    :schedule="editing"
    :category="category"
    :event-id="
      hasPeriods && periodId !== null && periodId !== NO_PERIOD
        ? periodId
        : undefined
    "
    :date="level === 'schedule' ? (dayId ?? undefined) : undefined"
    @update:open="emit('update:formOpen', $event)"
    @saved="emit('refresh')"
  />

  <AccessCodeDialog
    v-if="accessTarget"
    :open="true"
    :schedule-id="accessTarget.id"
    :title="`${subjectName(accessTarget)} · ${accessTarget.classroomName ?? '-'}`"
    @update:open="
      (value: boolean) => !value && emit('update:accessTarget', null)
    "
  />

  <MakeupDialog
    v-if="makeupTarget"
    :open="true"
    :schedule="{ ...makeupTarget, packageTitle: subjectName(makeupTarget) }"
    @update:open="
      (value: boolean) => !value && emit('update:makeupTarget', null)
    "
    @created="emit('refresh')"
  />

  <MakeupParticipantsDialog
    v-if="participantsTarget"
    :open="true"
    :schedule-id="participantsTarget.id"
    :type="participantsTarget.type"
    :title="`${subjectName(participantsTarget)} · ${participantsTarget.classroomName ?? '-'}`"
    @update:open="
      (value: boolean) => !value && emit('update:participantsTarget', null)
    "
  />

  <AlertDialog
    :open="cancelTarget !== null"
    @update:open="
      (value: boolean) => !value && emit('update:cancelTarget', null)
    "
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Batalkan jadwal?</AlertDialogTitle>
        <AlertDialogDescription>
          Jadwal {{ cancelTarget ? subjectName(cancelTarget) : '' }} untuk
          {{ cancelTarget?.classroomName ?? 'kelas ini' }} dibatalkan dan
          tokennya tidak berlaku lagi.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Kembali</AlertDialogCancel>
        <AlertDialogAction
          :disabled="cancelling"
          @click="emit('confirmCancel')"
        >
          Ya, batalkan
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
