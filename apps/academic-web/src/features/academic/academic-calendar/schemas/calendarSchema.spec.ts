import { describe, expect, it } from 'vitest'
import type { CalendarEventData } from '../types'
import {
  calendarFormSchema,
  initialCalendarFormValues,
  toCreateCalendarPayload,
  toUpdateCalendarPayload,
} from './calendarSchema'

const BASE_VALID = {
  title: 'Ujian Tengah Semester',
  description: 'Dilaksanakan di semua kelas',
  typeId: 'type-1',
  startDate: '2026-10-05',
  endDate: '2026-10-10',
  startTime: '08:00',
  endTime: '10:30',
  academicYearId: 'ay-1',
  isPublic: true,
}

describe('calendarFormSchema', () => {
  it('accepts valid payload with paired startTime and endTime', () => {
    const result = calendarFormSchema.safeParse(BASE_VALID)
    expect(result.success).toBe(true)
  })

  it('accepts valid all-day payload with empty startTime and endTime', () => {
    const result = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startTime: '',
      endTime: '',
      description: '',
    })
    expect(result.success).toBe(true)
  })

  it('rejects missing required title, typeId, startDate, or endDate', () => {
    const result = calendarFormSchema.safeParse({
      title: '   ',
      typeId: '',
      startDate: '',
      endDate: '',
      startTime: '',
      endTime: '',
      description: '',
      academicYearId: '',
    })
    expect(result.success).toBe(false)
    if (!result.success) {
      const paths = result.error.issues.map((issue) => issue.path[0])
      expect(paths).toContain('title')
      expect(paths).toContain('typeId')
      expect(paths).toContain('startDate')
      expect(paths).toContain('endDate')
    }
  })

  it('rejects endDate earlier than startDate', () => {
    const result = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startDate: '2026-10-10',
      endDate: '2026-10-05',
    })
    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.path).toEqual(['endDate'])
    }
  })

  it('rejects single-sided startTime without endTime', () => {
    const result = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startTime: '08:00',
      endTime: '',
    })
    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.path).toEqual(['endTime'])
    }
  })

  it('rejects single-sided endTime without startTime', () => {
    const result = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startTime: '',
      endTime: '10:30',
    })
    expect(result.success).toBe(false)
    if (!result.success) {
      expect(result.error.issues[0]?.path).toEqual(['endTime'])
    }
  })

  it('rejects endTime equal to or earlier than startTime', () => {
    const equalResult = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startTime: '08:00',
      endTime: '08:00',
    })
    expect(equalResult.success).toBe(false)
    if (!equalResult.success) {
      expect(equalResult.error.issues[0]?.path).toEqual(['endTime'])
    }

    const earlierResult = calendarFormSchema.safeParse({
      ...BASE_VALID,
      startTime: '10:30',
      endTime: '08:00',
    })
    expect(earlierResult.success).toBe(false)
    if (!earlierResult.success) {
      expect(earlierResult.error.issues[0]?.path).toEqual(['endTime'])
    }
  })

  it('initializes edit values extracting HH:MM from both HH:MM and ISO times', () => {
    const event: CalendarEventData = {
      id: 'cal-1',
      academicYearId: 'ay-existing',
      semesterId: null,
      title: 'Rapat Guru',
      typeId: 'type-2',
      startDate: '2026-08-17',
      endDate: '2026-08-18',
      startTime: '08:00',
      endTime: '10:30',
      description: 'Agenda semester ganjil',
      academicYear: { id: 'ay-existing', name: '2026/2027', isActive: true },
      semester: null,
      type: { id: 'type-2', name: 'Rapat' },
      classrooms: [],
      isPublic: true,
    }

    const values = initialCalendarFormValues(event)
    expect(values).toEqual({
      title: 'Rapat Guru',
      description: 'Agenda semester ganjil',
      typeId: 'type-2',
      startDate: '2026-08-17',
      endDate: '2026-08-18',
      startTime: '08:00',
      endTime: '10:30',
      academicYearId: 'ay-existing',
      isPublic: true,
    })
  })

  it('builds create and update payloads with HH:MM or null times', () => {
    const created = toCreateCalendarPayload(
      { ...BASE_VALID, startTime: '', endTime: '', description: '   ' },
      'ay-fallback',
    )
    expect(created).toEqual({
      academicYearId: 'ay-1',
      title: 'Ujian Tengah Semester',
      typeId: 'type-1',
      startDate: '2026-10-05',
      endDate: '2026-10-10',
      startTime: null,
      endTime: null,
      description: null,
      isPublic: true,
    })

    const updated = toUpdateCalendarPayload(
      {
        ...BASE_VALID,
        startTime: '',
        endTime: '',
        description: '',
        academicYearId: '',
      },
      false,
    )
    expect(updated).toEqual({
      title: 'Ujian Tengah Semester',
      typeId: 'type-1',
      startDate: '2026-10-05',
      endDate: '2026-10-10',
      startTime: null,
      endTime: null,
      description: null,
    })
    expect('academicYearId' in updated).toBe(false)
  })
})
