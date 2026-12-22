import { beforeEach, describe, expect, it, vi } from 'vitest'
import { abilitiesFor, examRoomService } from './examRoomService'

const { getMonitor } = vi.hoisted(() => ({ getMonitor: vi.fn() }))
vi.mock('../api/examRoomApi', () => ({
  examRoomApi: { getMonitor },
}))

const row = (seatNumber: number) => ({
  seatNumber,
  studentId: `st${seatNumber}`,
  studentName: `Siswa ${seatNumber}`,
  nis: String(seatNumber),
  classroomName: 'VII A',
  subjectName: 'Matematika',
  packageTitle: 'UAS Ganjil',
  scheduleId: 's1',
  totalQuestions: 40,
  session: null,
  absence: null,
})

const page = (rows: ReturnType<typeof row>[], total: number) => ({
  data: rows,
  meta: { total, room: { id: 'r1' } },
})

describe('examRoomService.loadRoster', () => {
  beforeEach(() => vi.clearAllMocks())

  it('reads every page until the roster total is reached', async () => {
    getMonitor
      .mockResolvedValueOnce(
        page(
          Array.from({ length: 100 }, (_, i) => row(i + 1)),
          130,
        ),
      )
      .mockResolvedValueOnce(
        page(
          Array.from({ length: 30 }, (_, i) => row(i + 101)),
          130,
        ),
      )

    const result = await examRoomService.loadRoster('r1', 'slot1')

    expect(result.data).toHaveLength(130)
    expect(result.total).toBe(130)
    expect(getMonitor).toHaveBeenCalledTimes(2)
    expect(getMonitor).toHaveBeenLastCalledWith('r1', {
      page: 2,
      limit: 100,
      slotId: 'slot1',
    })
  })

  it('counts a student once when the server repeats a page', async () => {
    const repeated = Array.from({ length: 100 }, (_, i) => row(i + 1))
    getMonitor
      .mockResolvedValueOnce(page(repeated, 250))
      .mockResolvedValueOnce(page(repeated, 250))
      .mockResolvedValueOnce(page(repeated, 250))

    const result = await examRoomService.loadRoster('r1', '')

    expect(result.data).toHaveLength(100)
    expect(result.total).toBe(250)
    expect(getMonitor).toHaveBeenCalledTimes(3)
  })

  it('returns what it read when the backend answers an empty page', async () => {
    const first = Array.from({ length: 100 }, (_, i) => row(i + 1))
    getMonitor
      .mockResolvedValueOnce(page(first, 140))
      .mockResolvedValueOnce(page([], 140))

    const result = await examRoomService.loadRoster('r1', '')

    expect(result.data).toHaveLength(100)
    expect(result.total).toBe(140)
  })
})

describe('examRoomService.loadMonitor', () => {
  beforeEach(() => vi.clearAllMocks())

  it('returns null meta when the page carries no room', async () => {
    getMonitor.mockResolvedValueOnce({
      data: [row(1)],
      meta: { total: 0, page: 1, limit: 0 },
    })

    const result = await examRoomService.loadMonitor('r1', {})

    expect(result.meta).toBeNull()
  })

  it('keeps meta that carries its room', async () => {
    const meta = { total: 1, room: { id: 'r1' } }
    getMonitor.mockResolvedValueOnce({ data: [row(1)], meta })

    const result = await examRoomService.loadMonitor('r1', {})

    expect(result.meta).toBe(meta)
  })
})

describe('abilitiesFor', () => {
  const check = (granted: string[]) =>
    abilitiesFor((code) => granted.includes(code))

  it('grants neither supervise nor recover for read-all only', () => {
    expect(check(['exam-rooms.read-all'])).toEqual({
      supervise: false,
      recover: false,
    })
  })

  it('grants supervise for exam-rooms.supervise and recover for exam-rooms.technician', () => {
    expect(check(['exam-rooms.supervise'])).toEqual({
      supervise: true,
      recover: false,
    })
    expect(check(['exam-rooms.technician'])).toEqual({
      supervise: false,
      recover: true,
    })
  })

  it('grants both abilities for exam-rooms.manage-all', () => {
    expect(check(['exam-rooms.manage-all'])).toEqual({
      supervise: true,
      recover: true,
    })
  })
})
