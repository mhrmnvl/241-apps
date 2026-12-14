<script setup lang="ts">
import { useId } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  MONITOR_STATUSES,
  monitorStatusLabel,
  type MonitorStatus,
  type RecoveryAction,
  type RoomMonitorParticipant,
} from '../types'
import RecordAbsenceDialog from './RecordAbsenceDialog.vue'
import RecordFieldNoteDialog from './RecordFieldNoteDialog.vue'
import SessionRecoveryDialog from './SessionRecoveryDialog.vue'
import SessionTimelineDialog from './SessionTimelineDialog.vue'

defineProps<{
  roomId: string
  slotId: string
  participants: RoomMonitorParticipant[]
  filterOpen: boolean
  status: MonitorStatus
  timelineTarget: RoomMonitorParticipant | null
  absenceTarget: RoomMonitorParticipant | null
  fieldNoteTarget: RoomMonitorParticipant | null
  notePicker: boolean
  recoveryTarget: RoomMonitorParticipant | null
  recoveryAction: RecoveryAction
  recoveryMaxExtendMinutes: number | null
  recoveryWindowOpen: boolean
}>()

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  'update:status': [value: MonitorStatus]
  'update:timelineTarget': [value: RoomMonitorParticipant | null]
  'update:absenceTarget': [value: RoomMonitorParticipant | null]
  'update:fieldNoteTarget': [value: RoomMonitorParticipant | null]
  'update:notePicker': [value: boolean]
  'update:recoveryTarget': [value: RoomMonitorParticipant | null]
  changed: []
}>()

const mobileStatusFieldId = useId()
</script>

<template>
  <Dialog
    :open="filterOpen"
    @update:open="emit('update:filterOpen', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Peserta</DialogTitle>
        <DialogDescription>Filter peserta berdasarkan status</DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          label="Status"
          :for="mobileStatusFieldId"
          floating
        >
          <Select
            :model-value="status"
            @update:model-value="emit('update:status', $event as MonitorStatus)"
          >
            <SelectTrigger
              :id="mobileStatusFieldId"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="option in MONITOR_STATUSES"
                :key="option"
                :value="option"
              >
                {{ monitorStatusLabel(option) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="status === 'ALL'"
          @click="emit('update:status', 'ALL')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <SessionTimelineDialog
    :open="timelineTarget !== null"
    :student-name="timelineTarget?.studentName ?? null"
    :session-id="timelineTarget?.session?.sessionId ?? null"
    @update:open="
      (value: boolean) => value || emit('update:timelineTarget', null)
    "
  />

  <RecordAbsenceDialog
    :open="absenceTarget !== null"
    :room-id="roomId"
    :slot-id="slotId"
    :participant="absenceTarget"
    @update:open="
      (value: boolean) => value || emit('update:absenceTarget', null)
    "
    @saved="emit('changed')"
  />

  <RecordFieldNoteDialog
    :open="fieldNoteTarget !== null || notePicker"
    :room-id="roomId"
    :slot-id="slotId"
    :participant="fieldNoteTarget"
    :participants="participants"
    @update:open="
      (value: boolean) => {
        if (value) return
        emit('update:fieldNoteTarget', null)
        emit('update:notePicker', false)
      }
    "
    @saved="emit('changed')"
  />

  <SessionRecoveryDialog
    :open="recoveryTarget !== null"
    :room-id="roomId"
    :student-id="recoveryTarget?.studentId ?? null"
    :student-name="recoveryTarget?.studentName ?? null"
    :session-id="recoveryTarget?.session?.sessionId ?? null"
    :action="recoveryAction"
    :max-extend-minutes="recoveryMaxExtendMinutes"
    :window-open="recoveryWindowOpen"
    @update:open="
      (value: boolean) => value || emit('update:recoveryTarget', null)
    "
    @done="emit('changed')"
  />
</template>
