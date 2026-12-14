<script setup lang="ts">
import { computed, ref, watch } from 'vue'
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
import RoomDrilldownTable from '../components/RoomDrilldownTable.vue'
import RoomOverviewRoomTable from '../components/RoomOverviewRoomTable.vue'
import type {
  RoomOverviewRow,
  RoomSlotPhase,
} from '../components/roomOverviewColumns'
import { useRoomDrilldown } from '../composables/useRoomDrilldown'
import { examRoomService } from '../services/examRoomService'
import type { RoomOverview } from '../types'

const router = useRouter()
const rooms = ref<RoomOverview[]>([])
const statusFilter = ref<'ALL' | RoomSlotPhase>('ALL')

function goTo(
  nextEventId: string | null,
  nextDayId: string | null = null,
  nextSubjectId: string | null = null,
) {
  if (nextEventId === null) {
    void router.push({ name: 'ExamRoomOverview' })
    return
  }
  const params: Record<string, string> = { eventId: nextEventId }
  if (nextDayId !== null) params.dayId = nextDayId
  if (nextDayId !== null && nextSubjectId !== null) {
    params.subjectId = nextSubjectId
  }
  void router.push({ name: 'ExamRoomOverviewPeriod', params })
}

const drill = useRoomDrilldown({
  leafLevel: 'room',
  baseTitle: 'Monitoring',
  baseHref: '/exam/rooms',
  eventHref: (id) =>
    id === null
      ? '/exam/rooms'
      : `/exam/rooms/period/${encodeURIComponent(id)}`,
  goTo,
  fetchPeriodReports: async (targetEventId) => {
    const [reportsResult, overviewResult] = await Promise.all([
      examRoomService.loadReports(targetEventId ?? undefined),
      examRoomService.loadOverview(targetEventId ?? undefined),
    ])
    rooms.value = overviewResult.success ? overviewResult.data : []
    return reportsResult
  },
})

const overviewByRoom = computed(
  () => new Map(rooms.value.map((room) => [room.id, room])),
)

const slotPhaseOf = (startsAt: string, endsAt: string): RoomSlotPhase => {
  const now = Date.now()
  if (now < Date.parse(startsAt)) return 'WAITING'
  if (now <= Date.parse(endsAt)) return 'ACTIVE'
  return 'FINISHED'
}

const filteredRooms = computed<RoomOverviewRow[]>(() => {
  const keyword = drill.search.value.trim().toLocaleLowerCase('id')
  return (drill.activeSubject.value?.rooms ?? [])
    .map((item) => {
      const base = overviewByRoom.value.get(item.roomId)
      const phase = slotPhaseOf(item.startsAt, item.endsAt)
      return {
        id: item.roomId,
        slotId: item.slotId,
        eventId: drill.eventId.value ?? base?.eventId ?? '',
        code: item.roomCode,
        name: item.roomName,
        building: base?.building ?? null,
        capacity: base?.capacity ?? item.registeredCount,
        registeredCount: base?.registeredCount ?? item.registeredCount,
        technicianName: base?.technicianName ?? null,
        currentSupervisorName: item.supervisorName ?? null,
        isSubstituted: base?.isSubstituted ?? false,
        isActiveNow: phase === 'ACTIVE',
        slotPhase: phase,
      }
    })
    .filter((room) => {
      if (
        statusFilter.value !== 'ALL' &&
        room.slotPhase !== statusFilter.value
      ) {
        return false
      }
      if (!keyword) return true
      return [
        room.name,
        room.currentSupervisorName ?? '',
        room.technicianName ?? '',
      ].some((value) => value.toLocaleLowerCase('id').includes(keyword))
    })
    .sort(
      (left, right) =>
        left.code.localeCompare(right.code, 'id', { numeric: true }) ||
        left.name.localeCompare(right.name, 'id', { numeric: true }),
    )
})

watch([drill.eventId, () => drill.activeSubject.value?.id ?? null], () => {
  drill.search.value = ''
  statusFilter.value = 'ALL'
  drill.page.value = 1
})

watch(
  statusFilter,
  () => {
    drill.page.value = 1
  },
  { flush: 'sync' },
)

function openRoom(room: RoomOverviewRow) {
  void router.push({
    path: `/exam/rooms/${room.id}`,
    query: {
      ...(room.slotId ? { slot: room.slotId } : {}),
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
        class="flex min-h-0 flex-1 flex-col overflow-auto px-4 pt-2 pb-4"
      >
        <div
          v-if="drill.error.value"
          class="m-4 space-y-3 rounded-md border p-4"
          role="alert"
        >
          <p class="text-control">{{ drill.error.value }}</p>
          <Button
            variant="outline"
            @click="
              drill.level.value === 'event'
                ? drill.loadEvents()
                : drill.loadPeriodData(drill.eventId.value)
            "
          >
            Coba lagi
          </Button>
        </div>
        <RoomOverviewRoomTable
          v-else-if="drill.level.value === 'room'"
          v-model:page="drill.page.value"
          v-model:page-size="drill.pageSize.value"
          v-model:search="drill.search.value"
          v-model:status-filter="statusFilter"
          :rooms="filteredRooms"
          :loading="drill.loading.value"
          @open-room="openRoom"
        />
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
      <CardFooter plain />
    </Card>
  </div>
</template>
