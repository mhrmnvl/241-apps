import { describe, expect, it } from 'vitest'
import type { Semester } from '@/features/lookup/semester'
import { cardHeaderOf } from './cardHeader'

const semester = (typeName: string, year: string): Semester =>
  ({
    id: 'semester-1',
    type: { id: 't', name: typeName, sequence: 1 },
    academicYear: { id: 'y', name: year },
  }) as Semester

describe('cardHeaderOf', () => {
  it('names the assessment from the period type and the period from its semester', () => {
    expect(
      cardHeaderOf(
        { type: 'MIDTERM', semesterId: 'semester-1' },
        semester('Ganjil', '2026/2027'),
        'MTs Persis 241',
      ),
    ).toEqual({
      title: 'Asesmen Sumatif Tengah Semester (ASTS)',
      period: 'Semester Ganjil Tahun Ajaran 2026/2027',
      school: 'MTs Persis 241',
    })
  })

  it('translates semester type codes and titles a final assessment', () => {
    const header = cardHeaderOf(
      { type: 'FINAL', semesterId: 'semester-1' },
      semester('Genap', '2026/2027'),
      '',
    )
    expect(header.title).toBe('Asesmen Sumatif Akhir Semester (ASAS)')
    expect(header.period).toBe('Semester Genap Tahun Ajaran 2026/2027')
  })

  it('leaves the title and period empty when the period is unknown', () => {
    expect(cardHeaderOf(null, null, '')).toMatchObject({
      title: '',
      period: '',
    })
  })
})
