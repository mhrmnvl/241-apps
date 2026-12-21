import type { RoomOverview, RoomReportSummary } from '../types'
import type { RoomOverviewRow, RoomSlotPhase } from './roomOverviewColumns'

function slotPhaseOf(startsAt: string, endsAt: string): RoomSlotPhase {
  const now = Date.now()
  if (now < Date.parse(startsAt)) return 'WAITING'
  if (now <= Date.parse(endsAt)) return 'ACTIVE'
  return 'FINISHED'
}

export function buildFilteredRoomOverviewRows(params: {
  items: RoomReportSummary[]
  overviewByRoom: Map<string, RoomOverview>
  eventId: string | null
  search: string
  statusFilter: 'ALL' | RoomSlotPhase
}): RoomOverviewRow[] {
  const keyword = params.search.trim().toLocaleLowerCase('id')
  return params.items
    .map((item) => {
      const base = params.overviewByRoom.get(item.roomId)
      const phase = slotPhaseOf(item.startsAt, item.endsAt)
      return {
        id: item.roomId,
        slotId: item.slotId,
        eventId: params.eventId ?? base?.eventId ?? '',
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
        params.statusFilter !== 'ALL' &&
        room.slotPhase !== params.statusFilter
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
}

export function buildRoomOverviewRoute(
  nextEventId: string | null,
  nextDayId: string | null = null,
  nextSubjectId: string | null = null,
) {
  if (nextEventId === null) return { name: 'ExamRoomOverview' }
  const params: Record<string, string> = { eventId: nextEventId }
  if (nextDayId !== null) params.dayId = nextDayId
  if (nextDayId !== null && nextSubjectId !== null) {
    params.subjectId = nextSubjectId
  }
  return { name: 'ExamRoomOverviewPeriod', params }
}

export function buildRoomDetailRoute(
  room: RoomOverviewRow,
  context: {
    eventId: string | null
    dayId: string | null
    subjectId: string | null
  },
) {
  return {
    path: `/exam/rooms/${room.id}`,
    query: {
      ...(room.slotId ? { slot: room.slotId } : {}),
      ...(context.eventId ? { periode: context.eventId } : {}),
      ...(context.dayId ? { hari: context.dayId } : {}),
      ...(context.subjectId ? { mapel: context.subjectId } : {}),
    },
  }
}
