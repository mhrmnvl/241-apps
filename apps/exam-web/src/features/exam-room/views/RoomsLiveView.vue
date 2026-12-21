<script setup lang="ts">
import { computed, watch } from 'vue'
import { useRouter } from 'vue-router'
import { BackButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import RoomDrilldownTable from '../components/RoomDrilldownTable.vue'
import RoomsLiveBody from '../components/RoomsLiveBody.vue'
import RoomsLiveDialogs from '../components/RoomsLiveDialogs.vue'
import { useAllRoomsMonitor } from '../composables/useAllRoomsMonitor'
import { useRoomDrilldown } from '../composables/useRoomDrilldown'
import { useRoomsLive } from '../composables/useRoomsLive'
import { abilitiesFor, examRoomService } from '../services/examRoomService'

const router = useRouter()
const { hasPermission } = useAuthSession()
const abilities = computed(() => abilitiesFor(hasPermission))

function goTo(
  nextEventId: string | null,
  nextDayId: string | null = null,
  nextSubjectId: string | null = null,
) {
  const params: Record<string, string> = {}
  if (nextEventId !== null) params.eventId = nextEventId
  if (nextDayId !== null) params.dayId = nextDayId
  if (nextDayId !== null && nextSubjectId !== null) {
    params.subjectId = nextSubjectId
  }
  void router.push({ name: 'ExamRoomsLive', params })
}

const drill = useRoomDrilldown({
  leafLevel: 'live',
  baseTitle: 'Monitoring Semua Ruang',
  baseHref: '/exam/monitoring',
  eventHref: (id) =>
    id === null
      ? '/exam/monitoring'
      : `/exam/monitoring/${encodeURIComponent(id)}`,
  goTo,
  fetchPeriodReports: (targetEventId) =>
    examRoomService.loadReports(targetEventId ?? undefined),
})

const selectedEventId = computed(() => drill.eventId.value ?? '')
const slotByRoomTarget = computed(
  () =>
    new Map(
      (drill.activeSubject.value?.rooms ?? []).map((item) => [
        item.roomId,
        item.slotId,
      ]),
    ),
)

const monitor = useAllRoomsMonitor({
  eventId: selectedEventId,
  slotByRoomTarget,
})

const live = useRoomsLive({
  rooms: monitor.rooms,
  slotByRoom: monitor.slotByRoom,
  nowMs: monitor.nowMs,
  loading: monitor.loading,
  eventId: drill.eventId,
  abilities,
  refresh: monitor.refresh,
  refreshNotes: monitor.refreshNotes,
})

watch(drill.eventId, () => {
  live.resetFilters()
  live.search.value = ''
  monitor.stop()
})

watch(
  () => drill.activeSubject.value?.id ?? null,
  (next) => {
    drill.search.value = ''
    drill.page.value = 1
    live.resetFilters()
    live.search.value = ''
    if (next !== null) monitor.start()
    else monitor.stop()
  },
  { immediate: true },
)

function openRoom(roomId: string) {
  const slot = slotByRoomTarget.value.get(roomId)
  void router.push({
    path: `/exam/rooms/${roomId}`,
    query: {
      from: 'monitoring',
      ...(slot ? { slot } : {}),
      ...(drill.eventId.value ? { periode: drill.eventId.value } : {}),
      ...(drill.dayId.value ? { hari: drill.dayId.value } : {}),
      ...(drill.subjectId.value ? { mapel: drill.subjectId.value } : {}),
    },
  })
}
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
            v-if="
              drill.level.value !== 'event' &&
              (drill.eventsAvailable.value || drill.level.value !== 'day')
            "
            :label="drill.backLabel.value"
            @click="drill.goBack()"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ drill.pageTitle.value }}
          </CardTitle>
        </div>
      </CardHeader>
      <CardContent
        v-if="drill.level.value !== 'live'"
        variant="standard"
        class="flex min-h-0 flex-1 flex-col overflow-auto"
      >
        <div
          v-if="drill.error.value && drill.level.value !== 'event'"
          class="m-4 space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ drill.error.value }}</p>
          <Button
            variant="outline"
            @click="drill.loadPeriodData(drill.eventId.value)"
          >
            Coba lagi
          </Button>
        </div>
        <RoomDrilldownTable
          v-else
          v-model:page="drill.page.value"
          v-model:page-size="drill.pageSize.value"
          v-model:search="drill.search.value"
          v-model:semester-id="drill.semesterId.value"
          v-model:event-status-filter="drill.eventStatusFilter.value"
          :level="drill.level.value"
          :events="drill.filteredEvents.value"
          :days="drill.filteredDays.value"
          :subjects="drill.filteredSubjects.value"
          :loading="drill.loading.value"
          @open-event="(event) => goTo(event.id)"
          @open-day="(day) => goTo(drill.eventId.value, day.id)"
          @open-subject="
            (subject) => goTo(drill.eventId.value, subject.dayKey, subject.id)
          "
        />
      </CardContent>
      <RoomsLiveBody
        v-else
        v-model:participant-page="live.participantPage.value"
        v-model:participant-page-size="live.participantPageSize.value"
        v-model:search="live.search.value"
        :error="monitor.error.value"
        :loading="monitor.loading.value"
        :totals="monitor.totals.value"
        :attention-total="live.attentionTotal.value"
        :sorted-rooms="live.sortedRooms.value"
        :now-ms="monitor.nowMs.value"
        :attention-by-room="live.attentionByRoom.value"
        :all-participants="live.allParticipants.value"
        :abilities="abilities"
        :room-name-of="live.roomNameOf"
        :note-columns="live.noteColumns.value"
        :notes="monitor.notes.value"
        :participant-columns="live.participantColumns.value"
        :paginated-participants="live.paginatedParticipants.value"
        :filtered-participants-count="live.filteredParticipants.value.length"
        :filter-fields="live.filterFields.value"
        :active-filters="live.activeFilters.value"
        @open-room="openRoom"
        @copy-token="live.copyToken"
        @reopen="(row) => live.recovery.openRecovery(row, 'reopen')"
        @release="(row) => live.recovery.openRecovery(row, 'release')"
        @timeline="(row) => (live.timelineTarget.value = row)"
        @add-note="live.notePicker.value = true"
        @open-filter="live.filterOpen.value = true"
      />
      <CardFooter plain />
    </Card>

    <RoomsLiveDialogs
      v-model:filter-open="live.filterOpen.value"
      v-model:absence-target="live.absenceTarget.value"
      v-model:field-note-target="live.fieldNoteTarget.value"
      v-model:note-picker="live.notePicker.value"
      v-model:timeline-target="live.timelineTarget.value"
      v-model:recovery-target="live.recovery.recoveryTarget.value"
      :filter-fields="live.filterFields.value"
      :active-filters="live.activeFilters.value"
      :absence-place="live.absencePlace.value"
      :all-participants="live.allParticipants.value"
      :place-of="live.placeOf"
      :recovery-room-id="live.recoveryRoomId.value"
      :recovery-action="live.recovery.recoveryAction.value"
      :recovery-max-extend-minutes="
        live.recovery.recoveryMaxExtendMinutes.value
      "
      :recovery-window-open="live.recovery.recoveryWindowOpen.value"
      @reset-filters="live.resetFilters()"
      @changed="live.changed()"
      @refresh="monitor.refresh()"
    />
  </div>
</template>
