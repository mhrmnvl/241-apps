import type { RoomOverview, RoomReportSummary } from '../types'
import type { RoomSlotPhase } from './roomOverviewColumns'

export interface MyAssignedRoomRow {
  key: string
  roomId: string
  slotId: string | null
  code: string
  name: string
  subject: string
  startsAt: string | null
  endsAt: string | null
  dayKey: string | null
  dayLabel: string | null
  registeredCount: number
  capacity: number
  phase: RoomSlotPhase
}

const PHASE_RANK: Record<RoomSlotPhase, number> = {
  ACTIVE: 0,
  WAITING: 1,
  FINISHED: 2,
}

const weekdayFormat = new Intl.DateTimeFormat('id-ID', { weekday: 'long' })
const dateFormat = new Intl.DateTimeFormat('id-ID', {
  day: 'numeric',
  month: 'short',
  year: 'numeric',
})
const fullDay = new Intl.DateTimeFormat('id-ID', {
  weekday: 'short',
  day: 'numeric',
  month: 'short',
  year: 'numeric',
})
const clock = new Intl.DateTimeFormat('id-ID', {
  hour: '2-digit',
  minute: '2-digit',
})

export function localDayKey(date: Date): string {
  const y = date.getFullYear()
  const m = String(date.getMonth() + 1).padStart(2, '0')
  const d = String(date.getDate()).padStart(2, '0')
  return `${y}-${m}-${d}`
}

export function formatAssignedDay(startsAt: string | null): string {
  return startsAt ? weekdayFormat.format(new Date(startsAt)) : '-'
}

export function formatAssignedDate(startsAt: string | null): string {
  return startsAt ? dateFormat.format(new Date(startsAt)) : '-'
}

export function formatAssignedTime(
  startsAt: string | null,
  endsAt: string | null,
): string {
  if (!startsAt || !endsAt) return '-'
  return `${clock.format(new Date(startsAt))}–${clock.format(new Date(endsAt))}`
}

function phaseOf(
  startsAt: string,
  endsAt: string,
  nowMs: number,
): RoomSlotPhase {
  if (nowMs < Date.parse(startsAt)) return 'WAITING'
  if (nowMs <= Date.parse(endsAt)) return 'ACTIVE'
  return 'FINISHED'
}

export function buildMyAssignedRoomRows(
  reports: RoomReportSummary[],
  rooms: RoomOverview[],
  nowMs = Date.now(),
): MyAssignedRoomRow[] {
  const byRoom = new Map(rooms.map((room) => [room.id, room]))
  const rows: MyAssignedRoomRow[] =
    reports.length > 0
      ? reports.map((item) => {
          const base = byRoom.get(item.roomId)
          const startDate = new Date(item.startsAt)
          return {
            key: `${item.roomId}:${item.slotId}`,
            roomId: item.roomId,
            slotId: item.slotId,
            code: item.roomCode,
            name: item.roomName,
            subject: item.subjectNames.join(', ') || '-',
            startsAt: item.startsAt,
            endsAt: item.endsAt,
            dayKey: localDayKey(startDate),
            dayLabel: fullDay.format(startDate),
            registeredCount: base?.registeredCount ?? item.registeredCount,
            capacity: base?.capacity ?? item.registeredCount,
            phase: phaseOf(item.startsAt, item.endsAt, nowMs),
          }
        })
      : rooms.map((room) => ({
          key: room.id,
          roomId: room.id,
          slotId: null,
          code: room.code,
          name: room.name,
          subject: '-',
          startsAt: null,
          endsAt: null,
          dayKey: null,
          dayLabel: null,
          registeredCount: room.registeredCount,
          capacity: room.capacity,
          phase: room.isActiveNow ? 'ACTIVE' : 'WAITING',
        }))

  return rows.sort((a, b) => {
    const rankDiff = PHASE_RANK[a.phase] - PHASE_RANK[b.phase]
    if (rankDiff !== 0) return rankDiff
    const aTime = a.startsAt ? Date.parse(a.startsAt) : 0
    const bTime = b.startsAt ? Date.parse(b.startsAt) : 0
    if (aTime !== bTime) {
      return a.phase === 'FINISHED' ? bTime - aTime : aTime - bTime
    }
    return a.code.localeCompare(b.code, 'id', { numeric: true })
  })
}

export function pickDefaultAssignedDay(
  rows: MyAssignedRoomRow[],
  nowMs = Date.now(),
): string {
  const todayKey = localDayKey(new Date(nowMs))
  if (rows.some((row) => row.dayKey === todayKey)) return todayKey
  const upcoming = rows.find(
    (row) =>
      row.dayKey !== null &&
      (row.phase === 'ACTIVE' || row.phase === 'WAITING'),
  )
  return upcoming?.dayKey ?? 'ALL'
}
