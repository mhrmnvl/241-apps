import { createHash } from 'node:crypto'
import { describe, expect, it } from 'vitest'
import { buildReportCardHtml } from './index'
import {
  printData,
  subjectsOfGrade,
  subjectsOfOldCard,
} from './subjectOrder.fixture'

const CARDS = {
  'grade 7, every score': printData(subjectsOfGrade(7), () => false),
  'grade 7, scores missing': printData(subjectsOfGrade(7), (i) => i % 3 === 0),
  'grade 7, no score': printData(subjectsOfGrade(7), () => true),
  'grade 8, every score': printData(subjectsOfGrade(8), () => false),
  'grade 8, scores missing': printData(subjectsOfGrade(8), (i) => i % 3 === 0),
  'grade 9, every score': printData(subjectsOfGrade(9), () => false),
  'grade 9, scores missing': printData(subjectsOfGrade(9), (i) => i % 3 === 0),
  'published card with renamed and deleted subjects': printData(
    subjectsOfOldCard(),
    () => false,
  ),
}

describe('order of subjects on the printed page', () => {
  it.each(Object.entries(CARDS))('prints the same page: %s', (_, card) => {
    const pages = (['scores', 'report', 'recap'] as const).map((part) =>
      createHash('sha256')
        .update(
          buildReportCardHtml(card, part).replaceAll(
            /url\('[^']*\/fonts\//g,
            "url('/fonts/",
          ),
        )
        .digest('hex'),
    )
    expect(pages).toMatchSnapshot()
  })

  it.each(['scores', 'report', 'recap'] as const)(
    'prints no %s page without the place of every subject',
    (part) => {
      const card = CARDS['grade 7, scores missing']
      const older = JSON.parse(
        JSON.stringify({ ...card, subjectPlacements: undefined }),
      )
      const incomplete = {
        ...card,
        subjectPlacements: card.subjectPlacements.slice(1),
      }
      for (const data of [older, incomplete]) {
        expect(() => buildReportCardHtml(data, part)).toThrow(
          expect.objectContaining({ code: 'SUBJECT_ORDER_UNAVAILABLE' }),
        )
      }
    },
  )

  it('prints the subjects of grade 7 in this order', () => {
    const page = buildReportCardHtml(CARDS['grade 7, scores missing'], 'scores')
    const rows = [...page.matchAll(/<tr>(.*?)<\/tr>/g)].map(([, row]) =>
      row.replace(/<[^>]+>/g, '|').replace(/\|+/g, '|'),
    )
    expect(rows).toMatchSnapshot()
  })
})
