import { describe, expect, it, vi } from 'vitest'
import type { RoomOverview, RoomReportSummary } from '../types'
import {
  buildMyAssignedRoomColumns,
  buildMyAssignedRoomRows,
  formatAssignedDate,
  formatAssignedDay,
  formatAssignedTime,
  localDayKey,
  pickDefaultAssignedDay,
} from './myAssignedRoomColumns'

const NOW = Date.parse('2026-12-19T02:00:00.000Z')

const report = (
  overrides: Partial<RoomReportSummary> = {},
): RoomReportSummary => ({
  roomId: 'r1',
  roomCode: 'R01',
  roomName: 'Ruang 01',
  slotId: 'slot1',
  startsAt: '2026-12-19T01:00:00.000Z',
  endsAt: '2026-12-19T03:00:00.000Z',
  status: 'DRAFT',
  registeredCount: 25,
  reportId: null,
  hasAttachment: false,
  attachmentName: null,
  subjectNames: ['Akidah Akhlak'],
  supervisorName: 'Pengawas 1',
  ...overrides,
})

const overview = (overrides: Partial<RoomOverview> = {}): RoomOverview => ({
  id: 'r1',
  eventId: 'e1',
  code: 'R01',
  name: 'Ruang 01',
  building: null,
  capacity: 30,
  registeredCount: 25,
  technicianName: 'Teknisi 1',
  currentSupervisorName: 'Pengawas 1',
  isSubstituted: false,
  isActiveNow: true,
  ...overrides,
})

describe('myAssignedRoomColumns', () => {
  it('sorts active sessions first, then earliest waiting, then newest finished', () => {
    const rows = buildMyAssignedRoomRows(
      [
        report({
          slotId: 'past',
          roomCode: 'R01',
          startsAt: '2026-12-18T01:00:00.000Z',
          endsAt: '2026-12-18T02:00:00.000Z',
        }),
        report({
          slotId: 'later',
          roomCode: 'R02',
          startsAt: '2026-12-20T01:00:00.000Z',
          endsAt: '2026-12-20T03:00:00.000Z',
        }),
        report({
          slotId: 'soon',
          roomCode: 'R03',
          startsAt: '2026-12-19T04:00:00.000Z',
          endsAt: '2026-12-19T05:00:00.000Z',
        }),
        report({
          slotId: 'now',
          roomCode: 'R04',
          startsAt: '2026-12-19T01:30:00.000Z',
          endsAt: '2026-12-19T02:30:00.000Z',
        }),
      ],
      [overview()],
      NOW,
    )

    expect(rows.map((entry) => [entry.slotId, entry.phase])).toEqual([
      ['now', 'ACTIVE'],
      ['soon', 'WAITING'],
      ['later', 'WAITING'],
      ['past', 'FINISHED'],
    ])
  })

  it('picks today by default when scheduled today, else nearest upcoming day, else ALL', () => {
    const todayRows = buildMyAssignedRoomRows([report()], [overview()], NOW)
    expect(pickDefaultAssignedDay(todayRows, NOW)).toBe(
      localDayKey(new Date(NOW)),
    )

    const upcomingRows = buildMyAssignedRoomRows(
      [
        report({
          startsAt: '2026-12-21T01:00:00.000Z',
          endsAt: '2026-12-21T03:00:00.000Z',
        }),
      ],
      [overview()],
      NOW,
    )
    expect(pickDefaultAssignedDay(upcomingRows, NOW)).toBe(
      localDayKey(new Date('2026-12-21T01:00:00.000Z')),
    )

    const pastRows = buildMyAssignedRoomRows(
      [
        report({
          startsAt: '2026-12-10T01:00:00.000Z',
          endsAt: '2026-12-10T03:00:00.000Z',
        }),
      ],
      [overview()],
      NOW,
    )
    expect(pickDefaultAssignedDay(pastRows, NOW)).toBe('ALL')
  })

  it('falls back to assigned overview rooms when no slots exist yet', () => {
    const rows = buildMyAssignedRoomRows(
      [],
      [
        overview({
          id: 'r2',
          code: 'R02',
          name: 'Ruang 02',
          isActiveNow: false,
        }),
        overview({
          id: 'r1',
          code: 'R01',
          name: 'Ruang 01',
          isActiveNow: true,
        }),
      ],
      NOW,
    )

    expect(
      rows.map((entry) => [entry.roomId, entry.phase, entry.slotId]),
    ).toEqual([
      ['r1', 'ACTIVE', null],
      ['r2', 'WAITING', null],
    ])
  })

  it('shows only the room name and splits day, date and time into separate columns', () => {
    const rows = buildMyAssignedRoomRows([report()], [overview()], NOW)
    const columns = buildMyAssignedRoomColumns(vi.fn())
    expect(columns.map((col) => col.id)).toEqual([
      'no',
      'room',
      'subject',
      'day',
      'date',
      'time',
      'registered',
      'status',
      'actions',
    ])
    const roomCol = columns.find((col) => col.id === 'room')!
    const roomText = (
      roomCol.cell as (ctx: { row: { original: (typeof rows)[0] } }) => string
    )({ row: { original: rows[0] } })

    expect(roomText).toBe('Ruang 01')
    expect(roomText).not.toContain('R01')
    expect(formatAssignedDay(rows[0].startsAt)).toBeTruthy()
    expect(formatAssignedDate(rows[0].startsAt)).toContain('2026')
    expect(formatAssignedTime(rows[0].startsAt, rows[0].endsAt)).toContain('–')
  })
})
