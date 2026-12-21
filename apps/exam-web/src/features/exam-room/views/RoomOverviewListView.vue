<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { AlertCircle } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import MyAssignedRoomsTable from '../components/MyAssignedRoomsTable.vue'
import RoomDrilldownTable from '../components/RoomDrilldownTable.vue'
import RoomOverviewRoomTable from '../components/RoomOverviewRoomTable.vue'
import type { MyAssignedRoomRow } from '../components/myAssignedRoomColumns'
import type {
  RoomOverviewRow,
  RoomSlotPhase,
} from '../components/roomOverviewColumns'
import {
  buildFilteredRoomOverviewRows,
  buildRoomDetailRoute,
  buildRoomOverviewRoute,
} from '../components/roomOverviewRows'
import { useMyAssignedRooms } from '../composables/useMyAssignedRooms'
import { useRoomDrilldown } from '../composables/useRoomDrilldown'
import { examRoomService } from '../services/examRoomService'
import type { RoomOverview } from '../types'

const router = useRouter()
const { hasPermission } = useAuthSession()
const rooms = ref<RoomOverview[]>([])
const statusFilter = ref<'ALL' | RoomSlotPhase>('ALL')
const redirected = ref(false)

const canReadAll = computed(
  () =>
    hasPermission('exam-rooms.read-all') ||
    hasPermission('exam-rooms.manage-all'),
)
const directMode = computed(() => !canReadAll.value)
const myRooms = useMyAssignedRooms(directMode)

const goTo = (
  eventId: string | null,
  dayId: string | null = null,
  subjectId: string | null = null,
) => void router.push(buildRoomOverviewRoute(eventId, dayId, subjectId))

const drill = useRoomDrilldown({
  enabled: canReadAll,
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

const filteredRooms = computed<RoomOverviewRow[]>(() =>
  buildFilteredRoomOverviewRows({
    items: drill.activeSubject.value?.rooms ?? [],
    overviewByRoom: overviewByRoom.value,
    eventId: drill.eventId.value,
    search: drill.search.value,
    statusFilter: statusFilter.value,
  }),
)

watch(
  [directMode, myRooms.loaded, myRooms.rows],
  ([direct, loaded, list]) => {
    if (!direct || !loaded || redirected.value || list.length !== 1) return
    redirected.value = true
    const only = list[0]
    void router.replace({
      path: `/exam/rooms/${only.roomId}`,
      query: only.slotId ? { slot: only.slotId } : undefined,
    })
  },
  { immediate: true },
)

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

const activeError = computed(() =>
  directMode.value ? myRooms.error.value : drill.error.value,
)

function retryLoad() {
  if (directMode.value) {
    void myRooms.refresh()
    return
  }
  if (drill.level.value === 'event') void drill.loadEvents()
  else void drill.loadPeriodData(drill.eventId.value)
}

function openAssignedRoom(row: MyAssignedRoomRow) {
  void router.push({
    path: `/exam/rooms/${row.roomId}`,
    query: row.slotId ? { slot: row.slotId } : undefined,
  })
}

const openRoom = (room: RoomOverviewRow) =>
  void router.push(
    buildRoomDetailRoute(room, {
      eventId: drill.eventId.value,
      dayId: drill.dayId.value,
      subjectId: drill.subjectId.value,
    }),
  )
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
              !directMode &&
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
            {{ directMode ? 'Monitoring' : drill.pageTitle.value }}
          </CardTitle>
        </div>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <Alert
          v-if="activeError"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>{{ activeError }}</span>
            <Button
              variant="outline"
              size="sm"
              @click="retryLoad"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>
        <MyAssignedRoomsTable
          v-else-if="directMode"
          :rows="myRooms.rows.value"
          :loading="myRooms.loading.value"
          @open-room="openAssignedRoom"
        />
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
