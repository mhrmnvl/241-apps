<script setup lang="ts">
import { ConfirmDialog } from '@mts241alikhlash/ui'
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

  <ConfirmDialog
    :open="cancelTarget !== null"
    title="Batalkan jadwal?"
    :description="`Jadwal ${cancelTarget ? subjectName(cancelTarget) : ''} untuk ${cancelTarget?.classroomName ?? 'kelas ini'} dibatalkan dan tokennya tidak berlaku lagi.`"
    confirm-label="Ya, batalkan"
    cancel-label="Kembali"
    :busy="cancelling"
    @update:open="
      (value: boolean) => !value && emit('update:cancelTarget', null)
    "
    @confirm="emit('confirmCancel')"
  />
</template>
