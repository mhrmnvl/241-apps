import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

const sources = [
  'documents/attendance-sheet.css',
  'documents/exam-schedule.css',
  'documents/grading-recap-sheet.css',
  'documents/score-sheet.css',
  'documents/staff-attendance-sheet.css',
  '../exam-room/components/RoomReportDocument.vue',
].map((path) => [path, readFileSync(new URL(path, import.meta.url), 'utf8')])

describe('exam print documents', () => {
  it.each(sources)('%s uses the shared print serif font', (_path, source) => {
    expect(source).toContain('font-family: var(--print-serif-font)')
    expect(source).not.toContain('Book Antiqua')
  })

  it('installs the shared print font when the app starts', () => {
    const main = readFileSync(
      new URL('../../app/main.ts', import.meta.url),
      'utf8',
    )
    expect(main).toContain('installPrintFont()')
  })
})
