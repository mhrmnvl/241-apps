import { describe, expect, it } from 'vitest'
import type { ScheduleDay, ScheduleTimeSlot } from '../types'
import { appliesOn, buildScheduleSheet, FREE_PERIOD } from './scheduleSheet'

const DAYS: ScheduleDay[] = [
  { value: 'MONDAY', label: 'Senin' },
  { value: 'TUESDAY', label: 'Selasa' },
]

const lessonSlot: ScheduleTimeSlot = {
  id: 'slot-1',
  name: 'Jam Ke-1',
  startTime: '1970-01-01T07:30:00.000Z',
  endTime: '1970-01-01T08:00:00.000Z',
  isLesson: true,
}

const ceremony: ScheduleTimeSlot = {
  id: 'slot-0',
  name: 'Upacara',
  startTime: '1970-01-01T07:30:00.000Z',
  endTime: '1970-01-01T08:30:00.000Z',
  isLesson: false,
  typeName: 'Ceremony',
  days: ['MONDAY'],
}

const base = {
  title: 'Jadwal Pelajaran Kelas VII-A',
  subtitle: 'SIAKAD 241',
  days: DAYS,
  isPersonal: false,
}

describe('appliesOn', () => {
  it('treats an empty day list as every day', () => {
    expect(appliesOn({ ...ceremony, days: [] }, 'TUESDAY')).toBe(true)
  })

  it('holds the ceremony to the day it happens', () => {
    expect(appliesOn(ceremony, 'MONDAY')).toBe(true)
    expect(appliesOn(ceremony, 'TUESDAY')).toBe(false)
  })
})

describe('buildScheduleSheet', () => {
  it('names the employee under a class timetable', () => {
    const sheet = buildScheduleSheet({
      ...base,
      timeSlots: [lessonSlot],
      lessonMap: {
        'slot-1': {
          MONDAY: {
            day: 'MONDAY',
            subject: { name: 'Matematika' },
            employee: { user: { profile: { name: 'Pak Ahmad' } } },
            classroom: { code: 'VII-A' },
          },
        },
      },
    })

    expect(sheet.rows[0]?.cells[0]).toEqual({
      title: 'Matematika',
      subtitle: 'Pak Ahmad',
    })
  })

  it('names the class under an employee own timetable', () => {
    const sheet = buildScheduleSheet({
      ...base,
      isPersonal: true,
      timeSlots: [lessonSlot],
      lessonMap: {
        'slot-1': {
          MONDAY: {
            day: 'MONDAY',
            subject: { name: 'Matematika' },
            employee: { user: { profile: { name: 'Pak Ahmad' } } },
            classroom: { code: 'VII-A' },
          },
        },
      },
    })

    expect(sheet.rows[0]?.cells[0]?.subtitle).toBe('VII-A')
  })

  it('marks a period with no lesson with a dash', () => {
    const sheet = buildScheduleSheet({
      ...base,
      timeSlots: [lessonSlot],
      lessonMap: {},
    })

    expect(sheet.rows[0]?.cells).toEqual([
      { title: FREE_PERIOD },
      { title: FREE_PERIOD },
    ])
  })

  it('leaves an interruption blank on days it does not happen and prints it on matching days', () => {
    const sheet = buildScheduleSheet({
      ...base,
      timeSlots: [ceremony],
      lessonMap: {},
    })

    expect(sheet.rows[0]?.isInterruption).toBe(true)
    expect(sheet.rows[0]?.cells.map((c) => c.title)).toEqual(['Upacara', ''])
  })

  it('reads clock off both ISO timestamps and HH:MM strings', () => {
    const hhmmSlot: ScheduleTimeSlot = {
      id: 'slot-hhmm',
      name: 'Jam Ke-1',
      startTime: '07:30',
      endTime: '08:10',
      isLesson: true,
    }
    expect(
      buildScheduleSheet({ ...base, timeSlots: [lessonSlot], lessonMap: {} })
        .rows[0]?.time,
    ).toBe('07.30 - 08.00')
    expect(
      buildScheduleSheet({ ...base, timeSlots: [hhmmSlot], lessonMap: {} })
        .rows[0]?.time,
    ).toBe('07.30 - 08.10')
  })

  it('draws a ceremony inside the periods it covers, not above them', () => {
    const secondPeriod: ScheduleTimeSlot = {
      ...lessonSlot,
      id: 'slot-2',
      name: 'Jam Ke-2',
      startTime: '1970-01-01T08:00:00.000Z',
      endTime: '1970-01-01T08:30:00.000Z',
    }

    const sheet = buildScheduleSheet({
      ...base,
      timeSlots: [ceremony, lessonSlot, secondPeriod],
      lessonMap: {},
    })

    expect(sheet.rows.map((row) => row.period)).toEqual([
      'Jam Ke-1',
      'Jam Ke-2',
    ])
    expect(sheet.rows[0]?.cells[0]).toEqual({
      title: 'Upacara',
      isInterruption: true,
    })
    expect(sheet.rows[1]?.cells[0]?.title).toBe('Upacara')
    expect(sheet.rows[0]?.cells[1]?.title).toBe(FREE_PERIOD)
  })

  it('writes a whole-school break once across the week', () => {
    const breakSlot: ScheduleTimeSlot = {
      id: 'slot-break',
      name: 'Istirahat Pertama',
      startTime: '1970-01-01T09:00:00.000Z',
      endTime: '1970-01-01T09:15:00.000Z',
      isLesson: false,
      typeName: 'Break',
    }

    const sheet = buildScheduleSheet({
      ...base,
      timeSlots: [breakSlot],
      lessonMap: {},
    })

    expect(sheet.rows[0]?.spansAllDays).toBe(true)
    expect(sheet.rows[0]?.cells).toEqual([{ title: 'Istirahat Pertama' }])
  })
})
