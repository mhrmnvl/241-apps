import { describe, expect, it } from 'vitest'
import { arrangeSubjects } from './arrangeReportCardSubjects'

const PLACES = [
  { subjectId: 'nahwu', parentLabel: 'Mapel Kepesantrenan', sortOrder: 9 },
  { subjectId: 'fikih', parentLabel: 'Pendidikan Agama Islam', sortOrder: 2 },
  { subjectId: 'math', parentLabel: null, sortOrder: 5 },
  { subjectId: 'akidah', parentLabel: 'Pendidikan Agama Islam', sortOrder: 1 },
]

describe('arrangeSubjects', () => {
  it('numbers groups and letters their subjects in the given order', () => {
    const arranged = arrangeSubjects(
      [
        { subjectId: 'nahwu', name: 'Nahwu' },
        { subjectId: 'math', name: 'Any new name' },
        { subjectId: 'fikih', name: 'Fikih' },
        { subjectId: 'akidah', name: 'Akidah Akhlak' },
      ],
      PLACES,
    )
    expect(
      arranged.map((entry) => [
        entry.number,
        entry.letter,
        entry.parentLabel,
        entry.subject.subjectId,
      ]),
    ).toEqual([
      [1, 'a', 'Pendidikan Agama Islam', 'akidah'],
      [1, 'b', 'Pendidikan Agama Islam', 'fikih'],
      [2, null, null, 'math'],
      [3, 'a', 'Mapel Kepesantrenan', 'nahwu'],
    ])
  })

  it('refuses when a subject has no place', () => {
    const subjects = [{ subjectId: 'new', name: 'Mapel Baru' }]
    expect(() => arrangeSubjects(subjects, PLACES)).toThrow(
      expect.objectContaining({ code: 'SUBJECT_ORDER_UNAVAILABLE' }),
    )
    expect(() => arrangeSubjects(subjects, undefined)).toThrow()
    expect(arrangeSubjects([], undefined)).toEqual([])
  })
})
