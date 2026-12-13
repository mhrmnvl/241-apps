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
import { LIVE_ALL, type LiveFilterField } from '../composables/useRoomsLive'
import type { RecoveryAction, RoomMonitorParticipant } from '../types'
import RecordAbsenceDialog from './RecordAbsenceDialog.vue'
import RecordFieldNoteDialog from './RecordFieldNoteDialog.vue'
import SessionRecoveryDialog from './SessionRecoveryDialog.vue'
import SessionTimelineDialog from './SessionTimelineDialog.vue'

defineProps<{
  filterOpen: boolean
  filterFields: LiveFilterField[]
  activeFilters: number
  absenceTarget: RoomMonitorParticipant | null
  absencePlace: { roomId: string; slotId: string } | null
  fieldNoteTarget: RoomMonitorParticipant | null
  notePicker: boolean
  allParticipants: RoomMonitorParticipant[]
  placeOf: (studentId: string) => { roomId: string; slotId: string } | null
  timelineTarget: RoomMonitorParticipant | null
  recoveryTarget: RoomMonitorParticipant | null
  recoveryRoomId: string
  recoveryAction: RecoveryAction
  recoveryMaxExtendMinutes: number | null
  recoveryWindowOpen: boolean
}>()

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  'update:absenceTarget': [value: RoomMonitorParticipant | null]
  'update:fieldNoteTarget': [value: RoomMonitorParticipant | null]
  'update:notePicker': [value: boolean]
  'update:timelineTarget': [value: RoomMonitorParticipant | null]
  'update:recoveryTarget': [value: RoomMonitorParticipant | null]
  resetFilters: []
  changed: []
  refresh: []
}>()

const filterId = useId()
</script>

<template>
  <Dialog
    :open="filterOpen"
    @update:open="emit('update:filterOpen', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Peserta</DialogTitle>
        <DialogDescription>
          Filter peserta berdasarkan ruang, tingkat dan kelas
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <FloatingLabelField
          v-for="field in filterFields"
          :key="field.key"
          :label="field.label"
          :for="`${filterId}-m-${field.key}`"
          floating
        >
          <Select
            :model-value="field.value"
            @update:model-value="(value) => field.set(String(value))"
          >
            <SelectTrigger
              :id="`${filterId}-m-${field.key}`"
              class="w-full"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="LIVE_ALL">{{ field.allLabel }}</SelectItem>
              <SelectItem
                v-for="option in field.options"
                :key="option.value"
                :value="option.value"
              >
                {{ option.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="activeFilters === 0"
          @click="emit('resetFilters')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <RecordAbsenceDialog
    :open="absenceTarget !== null"
    :room-id="absencePlace?.roomId ?? ''"
    :slot-id="absencePlace?.slotId ?? ''"
    :participant="absenceTarget"
    @update:open="
      (value: boolean) => value || emit('update:absenceTarget', null)
    "
    @saved="emit('changed')"
  />

  <RecordFieldNoteDialog
    :open="fieldNoteTarget !== null || notePicker"
    room-id=""
    slot-id=""
    :participant="fieldNoteTarget"
    :participants="allParticipants"
    :place="placeOf"
    @update:open="
      (value: boolean) => {
        if (value) return
        emit('update:fieldNoteTarget', null)
        emit('update:notePicker', false)
      }
    "
    @saved="emit('changed')"
  />

  <SessionTimelineDialog
    :open="timelineTarget !== null"
    :student-name="timelineTarget?.studentName ?? null"
    :session-id="timelineTarget?.session?.sessionId ?? null"
    @update:open="
      (value: boolean) => value || emit('update:timelineTarget', null)
    "
  />

  <SessionRecoveryDialog
    :open="recoveryTarget !== null"
    :room-id="recoveryRoomId"
    :student-id="recoveryTarget?.studentId ?? null"
    :student-name="recoveryTarget?.studentName ?? null"
    :session-id="recoveryTarget?.session?.sessionId ?? null"
    :action="recoveryAction"
    :max-extend-minutes="recoveryMaxExtendMinutes"
    :window-open="recoveryWindowOpen"
    @update:open="
      (value: boolean) => value || emit('update:recoveryTarget', null)
    "
    @done="emit('refresh')"
  />
</template>
