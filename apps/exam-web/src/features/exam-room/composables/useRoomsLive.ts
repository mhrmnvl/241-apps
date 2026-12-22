import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import { computed, h, ref, type ComputedRef, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import { buildLiveNoteColumns } from '../components/liveNoteColumns'
import { attentionOf } from '../components/roomAttention'
import { buildRoomParticipantColumns } from '../components/roomParticipantColumns'
import type { MonitorAbilities, RoomMonitorParticipant } from '../types'
import type { LiveRoom } from './useAllRoomsMonitor'
import { useRoomRecovery } from './useRoomRecovery'
import {
  LIVE_ALL,
  useRoomsLiveFilters,
  type LiveFilterField,
} from './useRoomsLiveFilters'

export { LIVE_ALL, type LiveFilterField }

export function useRoomsLive(options: {
  rooms: Ref<LiveRoom[]>
  slotByRoom: Ref<Map<string, string>>
  nowMs: Ref<number>
  loading: Ref<boolean>
  eventId: ComputedRef<string | null>
  abilities: ComputedRef<MonitorAbilities>
  refresh: () => Promise<void>
  refreshNotes: () => Promise<void>
}) {
  const timelineTarget = ref<RoomMonitorParticipant | null>(null)
  const notePicker = ref(false)
  const fieldNoteTarget = ref<RoomMonitorParticipant | null>(null)
  const absenceTarget = ref<RoomMonitorParticipant | null>(null)
  const recovery = useRoomRecovery()

  const allParticipants = computed(() =>
    options.rooms.value.flatMap((live) => live.participants),
  )

  const roomByStudent = computed(() => {
    const map = new Map<string, LiveRoom['room']>()
    for (const live of options.rooms.value) {
      for (const row of live.participants) map.set(row.studentId, live.room)
    }
    return map
  })

  const roomNameOf = (row: RoomMonitorParticipant): string =>
    roomByStudent.value.get(row.studentId)?.name ?? '-'

  const roomGrades = (live: LiveRoom): string[] =>
    [
      ...new Set(
        live.participants
          .map((row) => gradeOfClassroom(row.classroomName ?? null))
          .filter((grade) => grade !== '-'),
      ),
    ].sort(compareGrades)

  const sortedRooms = computed(() =>
    [...options.rooms.value].sort(
      (left, right) =>
        compareGrades(
          roomGrades(left)[0] ?? null,
          roomGrades(right)[0] ?? null,
        ) ||
        left.room.code.localeCompare(right.room.code, 'id', { numeric: true }),
    ),
  )

  const filters = useRoomsLiveFilters({
    sortedRooms,
    allParticipants,
    roomByStudent,
    loading: options.loading,
    eventId: options.eventId,
  })

  const attentionByRoom = computed(() => {
    const counts = new Map<string, number>()
    for (const live of options.rooms.value) {
      counts.set(
        live.room.id,
        attentionOf(live.participants, options.nowMs.value).length,
      )
    }
    return counts
  })

  const attentionTotal = computed(() =>
    [...attentionByRoom.value.values()].reduce((sum, count) => sum + count, 0),
  )

  async function copyToken(code: string) {
    try {
      await navigator.clipboard.writeText(code)
      toast.success('Token disalin.')
    } catch {
      toast.error('Token tidak dapat disalin.')
    }
  }

  const recoveryRoomId = computed(() =>
    recovery.recoveryTarget.value === null
      ? ''
      : (roomByStudent.value.get(recovery.recoveryTarget.value.studentId)?.id ??
        ''),
  )

  function placeOf(
    studentId: string,
  ): { roomId: string; slotId: string } | null {
    const room = roomByStudent.value.get(studentId)
    if (room === undefined) return null
    const slotId = options.slotByRoom.value.get(room.id)
    return slotId === undefined ? null : { roomId: room.id, slotId }
  }

  const absencePlace = computed(() =>
    absenceTarget.value === null
      ? null
      : placeOf(absenceTarget.value.studentId),
  )

  function changed() {
    void options.refresh()
    void options.refreshNotes()
  }

  const participantColumns = computed<
    DataTableColumnDef<RoomMonitorParticipant>[]
  >(() => [
    {
      id: 'room',
      header: 'Ruang',
      meta: { align: 'center', mobileLabel: 'Ruang', mobileValue: roomNameOf },
      cell: ({ row }) => h('span', roomNameOf(row.original)),
    },
    ...buildRoomParticipantColumns({
      ...options.abilities.value,
      onTimeline: (row) => {
        timelineTarget.value = row
      },
      onAbsence: (row) => {
        absenceTarget.value = row
      },
      onFieldNote: (row) => {
        fieldNoteTarget.value = row
      },
      onRelease: (row) => recovery.openRecovery(row, 'release'),
      onReopen: (row) => recovery.openRecovery(row, 'reopen'),
      onReset: (row) => recovery.openRecovery(row, 'reset'),
      onExtendTime: (row) => recovery.openRecovery(row, 'extend-time'),
      onAllowLate: (row) => recovery.openRecovery(row, 'allow-late'),
    }),
  ])

  const noteColumns = computed(() =>
    buildLiveNoteColumns(allParticipants.value),
  )

  return {
    ...filters,
    timelineTarget,
    notePicker,
    fieldNoteTarget,
    absenceTarget,
    recovery,
    recoveryRoomId,
    absencePlace,
    allParticipants,
    sortedRooms,
    roomNameOf,
    attentionByRoom,
    attentionTotal,
    participantColumns,
    noteColumns,
    copyToken,
    placeOf,
    changed,
  }
}
