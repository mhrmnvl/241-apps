import { describe, expect, test } from 'bun:test'
import { formatSourceProblems } from './check-format-source.mjs'

const FILE = 'apps/exam-web/src/view.ts'

describe('formatSourceProblems', () => {
  test.each([
    ['date formatter', "const f = new Intl.DateTimeFormat('id-ID')"],
    ['formatter without new', 'Intl.DateTimeFormat().resolvedOptions()'],
    ['number formatter', "new Intl.NumberFormat('id-ID')"],
    ['locale string', "value.toLocaleString('id-ID')"],
    ['locale date', "date.toLocaleDateString('id-ID')"],
    ['locale time', "date\n  .toLocaleTimeString('id-ID')"],
  ])('rejects a %s', (_, source) => {
    expect(formatSourceProblems(FILE, source)).toHaveLength(1)
  })

  test('names the line', () => {
    expect(
      formatSourceProblems(FILE, "const a = 1\nnew Intl.NumberFormat('id')")[0],
    ).toStartWith(`${FILE}:2:`)
  })

  test.each([
    [
      'the shared helper',
      "import { formatDate } from '@mts241alikhlash/web-shared/utils/format'\nformatDate(value)",
    ],
    ['a sorting collator', "new Intl.Collator('id', { numeric: true })"],
  ])('accepts %s', (_, source) => {
    expect(formatSourceProblems(FILE, source)).toEqual([])
  })

  test('accepts the format module itself', () => {
    expect(
      formatSourceProblems(
        'packages/web-shared/src/utils/format.ts',
        "new Intl.DateTimeFormat('id-ID')",
      ),
    ).toEqual([])
  })
})
