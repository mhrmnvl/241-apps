import { describe, expect, it } from 'vitest'
import {
  exampleDayActivities,
  exampleLetters,
  exampleMilestones,
  exampleOrganizations,
} from '../utils/profileExamples'
import {
  dayActivitiesFormSchema,
  lettersFormSchema,
  milestonesFormSchema,
  organizationsFormSchema,
} from './schoolLifeFormSchemas'

function dayProblems(...times: string[]): string[] {
  const rows = times.map((startTime) => ({ startTime, title: 'A', text: 'B' }))
  const result = dayActivitiesFormSchema.safeParse(rows)
  return (result.error?.issues ?? []).map(
    ({ path, message }) => `${String(path[0])}: ${message}`,
  )
}

function letterProblem(needs: string): string | undefined {
  const result = lettersFormSchema.safeParse([{ name: 'Surat', needs }])
  return result.error?.issues[0]?.message
}

describe('school life in the profile form', () => {
  it('accepts every example and an empty list', () => {
    for (const [schema, example] of [
      [organizationsFormSchema, exampleOrganizations()],
      [milestonesFormSchema, exampleMilestones()],
      [dayActivitiesFormSchema, exampleDayActivities()],
      [lettersFormSchema, exampleLetters()],
    ] as const) {
      expect(example.length).toBeGreaterThan(0)
      expect(schema.safeParse(example).success).toBe(true)
      expect(schema.safeParse([]).success).toBe(true)
    }
  })

  it('keeps the times of a day apart and inside the slider', () => {
    expect(dayProblems('05:00', '21:00')).toEqual([])
    expect(dayProblems('04:59', '21:01')).toEqual([
      '0: Jam harus antara 05:00 dan 21:00.',
      '1: Jam harus antara 05:00 dan 21:00.',
    ])
    expect(dayProblems('07:00', '08:00', '07:00')).toEqual([
      '2: Jam ini sudah dipakai kegiatan lain.',
    ])
    expect(dayProblems('')[0]).toBe('0: Jam mulai wajib diisi.')
  })

  it('reads the needs of a letter line by line', () => {
    const lines = (count: number) => Array(count).fill('Syarat').join('\n')
    expect(letterProblem(` \n${lines(6)}\n\n`)).toBeUndefined()
    expect(letterProblem(' \n ')).toBe('Tulis minimal satu syarat.')
    expect(letterProblem(lines(7))).toBe('Maksimal 6 syarat.')
    expect(letterProblem('x'.repeat(100))).toBeUndefined()
    expect(letterProblem('x'.repeat(101))).toBe(
      'Setiap syarat maksimal 100 karakter.',
    )
  })

  it('stops at the most rows that the page can show', () => {
    const row = { name: 'A', year: '1', title: 'A', text: 'B', needs: 'C' }
    for (const [schema, max] of [
      [organizationsFormSchema, 8],
      [milestonesFormSchema, 5],
      [lettersFormSchema, 6],
    ] as const) {
      expect(schema.safeParse(Array(max).fill(row)).success).toBe(true)
      expect(schema.safeParse(Array(max + 1).fill(row)).success).toBe(false)
    }
  })
})
