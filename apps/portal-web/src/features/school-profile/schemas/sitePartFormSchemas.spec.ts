import { describe, expect, it } from 'vitest'
import type { z } from 'zod'
import {
  exampleFacilities,
  examplePillars,
  exampleSafetyGuides,
  exampleSupportWays,
  exampleVisit,
} from '../utils/profileExamples'
import {
  facilitiesFormSchema,
  pillarsFormSchema,
  safetyGuidesFormSchema,
  supportWaysFormSchema,
  videoFormSchema,
  visitFormSchema,
} from './sitePartFormSchemas'

function problems(schema: z.ZodType, value: object): string[] {
  const issues = schema.safeParse(value).error?.issues ?? []
  return issues.map(({ path, message }) => `${path.join('.')}: ${message}`)
}

const text = { title: 'Judul', text: 'Penjelasan' }

describe('site parts in the profile form', () => {
  it('accepts every example', () => {
    for (const [schema, example] of [
      [facilitiesFormSchema, exampleFacilities()],
      [visitFormSchema, exampleVisit()],
      [pillarsFormSchema, examplePillars()],
      [supportWaysFormSchema, exampleSupportWays()],
      [safetyGuidesFormSchema, exampleSafetyGuides()],
    ] as const) {
      expect(problems(schema, example)).toEqual([])
    }
  })

  it('refuses a building that is used twice', () => {
    const [mosque] = exampleFacilities()
    expect(problems(facilitiesFormSchema, [mosque, mosque])).toEqual([
      '1.building: Bangunan ini sudah dipakai.',
    ])
  })

  it('needs both an address and a title, or neither', () => {
    const address = 'https://youtu.be/dQw4w9WgXcQ'
    expect(problems(videoFormSchema, { address: '', title: '' })).toEqual([])
    expect(problems(videoFormSchema, { address, title: 'Tur' })).toEqual([])
    expect(problems(videoFormSchema, { address, title: '' })).toEqual([
      'title: Judul wajib diisi.',
    ])
    expect(
      problems(videoFormSchema, { address: 'https://a.b', title: 'Tur' }),
    ).toEqual(['address: Tempel alamat satu video dari YouTube.'])
  })

  it('takes a visit whole or not at all', () => {
    const empty = { days: [], times: '', maxPeople: '' }
    expect(problems(visitFormSchema, empty)).toEqual([])
    expect(problems(visitFormSchema, { ...empty, days: [1] })).toEqual([
      'times: Tulis minimal satu jam.',
      'maxPeople: Isi angka 1 sampai 200.',
    ])
    expect(
      problems(visitFormSchema, {
        days: [1],
        times: '08.00\n08:00',
        maxPeople: '201',
      }),
    ).toEqual([
      'times: Ada jam yang sama.',
      'maxPeople: Isi angka 1 sampai 200.',
    ])
    expect(
      problems(visitFormSchema, { days: [1], times: '24.00', maxPeople: '1' }),
    ).toEqual(['times: Tulis jam seperti 08.00, satu per baris.'])
  })

  it('takes three pillars or none', () => {
    expect(problems(pillarsFormSchema, [])).toEqual([])
    expect(problems(pillarsFormSchema, [text, text])).toEqual([
      ': Isi tepat tiga gerbang, atau hapus semuanya.',
    ])
  })

  it('keeps long numbers out of the ways to help', () => {
    const way = (value: string) =>
      problems(supportWaysFormSchema, [{ ...text, text: value }]).length
    expect(way('Tahun 2026-2027, ruang 1234567')).toBe(0)
    expect(way('Kirim ke 12345678')).toBe(1)
  })
})
