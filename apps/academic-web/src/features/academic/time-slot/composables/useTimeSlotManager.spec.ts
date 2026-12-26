import { beforeEach, describe, expect, it, vi } from 'vitest'
import { timeSlotApi } from '../api/timeSlotApi'
import type { TimeSlotType } from '../types'
import { useTimeSlotManager } from './useTimeSlotManager'

const LESSON: TimeSlotType = {
  id: 'lesson',
  code: 'LESSON',
  name: 'Jam Pelajaran',
  isLesson: true,
  days: [],
  defaultDurationMinutes: 40,
}

const BREAK: TimeSlotType = {
  id: 'break',
  code: 'BREAK',
  name: 'Istirahat',
  isLesson: false,
  days: [],
  defaultDurationMinutes: 15,
}

function manager() {
  const m = useTimeSlotManager()
  m.types.value = [LESSON, BREAK]
  return m
}

describe('useTimeSlotManager', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('says that loading failed until a retry succeeds', async () => {
    vi.spyOn(timeSlotApi, 'listTypes').mockResolvedValue([LESSON])
    const list = vi
      .spyOn(timeSlotApi, 'list')
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValue([])
    const m = useTimeSlotManager()

    await m.load()
    expect(m.loadFailed.value).toBe(true)

    await m.load()
    expect(m.loadFailed.value).toBe(false)
    expect(list).toHaveBeenCalledTimes(2)
  })

  it('loads time slots without passing a limit query parameter', async () => {
    const listSpy = vi.spyOn(timeSlotApi, 'list').mockResolvedValue([
      {
        id: 'ts-1',
        name: 'Jam ke-1',
        startTime: '07:00',
        endTime: '07:40',
        order: 1,
        typeId: LESSON.id,
        type: LESSON,
      },
    ])
    const typesSpy = vi
      .spyOn(timeSlotApi, 'listTypes')
      .mockResolvedValue([LESSON, BREAK])

    const m = useTimeSlotManager()
    await m.load()

    expect(listSpy).toHaveBeenCalledWith()
    expect(typesSpy).toHaveBeenCalledWith()
    expect(m.rows.value).toHaveLength(1)
    expect(m.rows.value[0]?.startTime).toBe('07:00')
    expect(m.rows.value[0]?.endTime).toBe('07:40')
  })

  it('adds unchosen blank-end rows chained from previous end time', () => {
    const { rows, addRow, applyType } = manager()
    addRow()
    const first = rows.value[0]
    expect(first?.typeId).toBe('')
    expect(first?.endTime).toBe('')
    expect(first?.startTime).toBe('07:00')

    if (first) applyType(first, LESSON.id)
    addRow()
    expect(rows.value[0]?.endTime).toBe('07:40')
    expect(rows.value[1]?.startTime).toBe('07:40')
  })

  it('re-derives end time when type changes and preserves custom length when start shifts', () => {
    const { rows, addRow, applyType, applyStart } = manager()
    addRow()
    const row = rows.value[0]
    expect(row).toBeDefined()
    if (!row) return

    applyType(row, LESSON.id)
    expect(row.endTime).toBe('07:40')
    applyType(row, BREAK.id)
    expect(row.endTime).toBe('07:15')

    row.endTime = '07:35'
    applyStart(row, '08:00')
    expect(row.endTime).toBe('08:35')
  })

  it('reports gapBefore only when adjacent slots have a non-zero gap', () => {
    const { rows, addRow, applyType, applyStart, gapBefore } = manager()
    addRow()
    if (rows.value[0]) applyType(rows.value[0], LESSON.id)
    expect(gapBefore(0)).toBeNull()

    addRow()
    if (rows.value[1]) applyType(rows.value[1], LESSON.id)
    expect(gapBefore(1)).toBeNull()

    if (rows.value[1]) applyStart(rows.value[1], '07:50')
    expect(gapBefore(1)).toBe(10)
  })

  function slot(id: string, order: number) {
    return {
      id,
      name: `Jam ${id}`,
      startTime: '07:00',
      endTime: '07:40',
      order,
      typeId: LESSON.id,
      type: LESSON,
    }
  }

  async function swapped() {
    vi.spyOn(timeSlotApi, 'listTypes').mockResolvedValue([LESSON])
    const list = vi
      .spyOn(timeSlotApi, 'list')
      .mockResolvedValue([slot('a', 1), slot('b', 2), slot('c', 3)])
    const m = useTimeSlotManager()
    await m.load()
    const [first, second] = m.rows.value
    if (first) first.order = 2
    if (second) second.order = 1
    return { m, list }
  }

  it('sends all changed rows in one request, so two rows can swap places', async () => {
    const { m } = await swapped()
    const save = vi
      .spyOn(timeSlotApi, 'save')
      .mockResolvedValue([slot('b', 1), slot('a', 2), slot('c', 3)])

    expect(await m.saveAll()).toEqual({ success: true })
    expect(save).toHaveBeenCalledTimes(1)
    expect(save.mock.calls[0]?.[0]).toMatchObject([
      { id: 'a', order: 2 },
      { id: 'b', order: 1 },
    ])
    expect(m.rows.value.map((row) => row.id)).toEqual(['b', 'a', 'c'])
    expect(m.hasChanges.value).toBe(false)
  })

  it('keeps what was typed when the server refuses', async () => {
    const { m, list } = await swapped()
    vi.spyOn(timeSlotApi, 'save').mockRejectedValue(new Error('refused'))

    expect(await m.saveAll()).toEqual({ success: false })
    expect(list).toHaveBeenCalledTimes(1)
    expect(m.rows.value.map((row) => row.order)).toEqual([2, 1, 3])
    expect(m.hasChanges.value).toBe(true)
  })
})
