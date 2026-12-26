import { describe, expect, it } from 'vitest'
import { arrangeScoreSubjects } from './arrangeReportCardSubjects'

describe('arrangeNilaiSubjects', () => {
  it('orders PAI, core, Muatan Lokal, and unlisted subjects under Mapel Kepesantrenan', () => {
    const arranged = arrangeScoreSubjects([
      { subjectId: 's-nahwu', name: 'Nahwu' },
      { subjectId: 's-fiqih', name: 'Fiqih' },
      { subjectId: 's-math', name: 'Matematika' },
      { subjectId: 's-sunda', name: 'Bahasa Sunda' },
      { subjectId: 's-aqidah', name: 'Akidah Akhlak' },
    ])

    expect(
      arranged.map((entry) => ({
        number: entry.number,
        parent: entry.parentLabel,
        letter: entry.letter,
        name: entry.subject.name,
      })),
    ).toEqual([
      {
        number: 1,
        parent: 'Pendidikan Agama Islam',
        letter: 'a',
        name: 'Akidah Akhlak',
      },
      {
        number: 1,
        parent: 'Pendidikan Agama Islam',
        letter: 'b',
        name: 'Fiqih',
      },
      { number: 2, parent: null, letter: null, name: 'Matematika' },
      { number: 3, parent: 'Muatan Lokal', letter: 'a', name: 'Bahasa Sunda' },
      { number: 4, parent: 'Mapel Kepesantrenan', letter: 'a', name: 'Nahwu' },
    ])
  })
})
