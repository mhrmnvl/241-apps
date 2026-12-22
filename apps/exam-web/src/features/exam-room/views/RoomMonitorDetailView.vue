<script setup lang="ts">
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import RoomActionQueue from '../components/RoomActionQueue.vue'
import RoomInfoCard from '../components/RoomInfoCard.vue'
import RoomMonitorDialogs from '../components/RoomMonitorDialogs.vue'
import RoomMonitorParticipantsCard from '../components/RoomMonitorParticipantsCard.vue'
import RoomMonitorSummaryCards from '../components/RoomMonitorSummaryCards.vue'
import RoomNotesCard from '../components/RoomNotesCard.vue'
import RoomSessionCard from '../components/RoomSessionCard.vue'
import { useRoomMonitorDetail } from '../composables/useRoomMonitorDetail'

const {
  router,
  roomId,
  slotId,
  monitor,
  abilities,
  notePicker,
  filterOpen,
  rotateTokenOpen,
  extendRoomOpen,
  noteRefresh,
  activeSlot,
  noSlotAssigned,
  timelineTarget,
  absenceTarget,
  fieldNoteTarget,
  recovery,
  tokenMinutes,
  columns,
  backTarget,
  backLabel,
  changed,
  copyToken,
} = useRoomMonitorDetail()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            :label="backLabel"
            @click="router.push(backTarget)"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ monitor.room.value?.name ?? 'Ruang Ujian' }}
          </CardTitle>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="monitor.failed.value && monitor.error.value"
          variant="destructive"
          role="alert"
        >
          <AlertDescription>{{ monitor.error.value }}</AlertDescription>
        </Alert>

        <div class="grid gap-4 md:grid-cols-2">
          <RoomInfoCard
            class="md:col-span-2"
            :room="monitor.room.value"
            :subject="monitor.participants.value[0]?.subjectName ?? null"
            :registered="monitor.summary.value?.totalRegistered ?? null"
          />
          <RoomMonitorSummaryCards :summary="monitor.summary.value" />
          <RoomSessionCard
            :token="monitor.token.value"
            :minutes-left="tokenMinutes"
            :starts-at="
              monitor.examWindow?.value?.startsAt ??
              activeSlot?.startsAt ??
              null
            "
            :ends-at="
              monitor.examWindow?.value?.endsAt ?? activeSlot?.endsAt ?? null
            "
            :now-ms="monitor.nowMs.value"
            :staleness="monitor.staleness.value"
            :seconds-since="monitor.secondsSinceLastSuccess.value"
            :can-operate="abilities.recover && monitor.room.value !== null"
            @copy="copyToken"
            @rotate-token="rotateTokenOpen = true"
            @extend-time="extendRoomOpen = true"
          />
        </div>

        <div class="grid gap-4">
          <RoomActionQueue
            :participants="monitor.participants.value"
            :can-recover="abilities.recover"
            @reopen="(row) => recovery.openRecovery(row, 'reopen')"
            @release="(row) => recovery.openRecovery(row, 'release')"
            @timeline="(row) => (timelineTarget = row)"
          />

          <RoomNotesCard
            :room-id="roomId"
            :slot-id="slotId"
            :participants="monitor.participants.value"
            :can-add="abilities.supervise || abilities.recover"
            :refresh-key="noteRefresh"
            @add="notePicker = true"
          />

          <RoomMonitorParticipantsCard
            v-model:status="monitor.status.value"
            v-model:search="monitor.search.value"
            v-model:page="monitor.page.value"
            v-model:page-size="monitor.pageSize.value"
            :columns="columns"
            :participants="monitor.participants.value"
            :total-items="monitor.totalItems.value"
            :loading="monitor.loading.value"
            :no-slot-assigned="noSlotAssigned"
            @open-filter="filterOpen = true"
          />
        </div>
      </CardContent>
      <CardFooter plain />
    </Card>

    <RoomMonitorDialogs
      v-model:filter-open="filterOpen"
      v-model:rotate-token-open="rotateTokenOpen"
      v-model:extend-room-open="extendRoomOpen"
      v-model:status="monitor.status.value"
      v-model:timeline-target="timelineTarget"
      v-model:absence-target="absenceTarget"
      v-model:field-note-target="fieldNoteTarget"
      v-model:note-picker="notePicker"
      v-model:recovery-target="recovery.recoveryTarget.value"
      :room-id="roomId"
      :room="monitor.room.value"
      :slot-id="slotId"
      :participants="monitor.participants.value"
      :recovery-action="recovery.recoveryAction.value"
      :recovery-max-extend-minutes="recovery.recoveryMaxExtendMinutes.value"
      :recovery-window-open="recovery.recoveryWindowOpen.value"
      @changed="changed()"
    />
  </div>
</template>
