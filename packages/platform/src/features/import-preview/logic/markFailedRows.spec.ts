import { describe, expect, it } from 'vitest'
import type { ImportPreviewRow, ImportResolveDecision } from '../types'
import { markFailedRows } from './markFailedRows'

function refusal(code: string) {
  return { code, message: code, data: {} }
}

interface Row {
  nis: string
}

const first: Row = { nis: '001' }
const second: Row = { nis: '002' }

const rows: ImportPreviewRow<Row>[] = [
  { row: 2, status: 'SUCCESS', data: first },
  { row: 3, status: 'SUCCESS', data: second },
]

const decisions: ImportResolveDecision<Row>[] = [
  { action: 'update', data: first },
  { action: 'update', data: second },
]

describe('markFailedRows', () => {
  it('marks the row the failed decision came from, and only that one', () => {
    const result = markFailedRows(rows, decisions, [
      { index: 1, error: refusal('STUDENT_NIS_EXISTS') },
    ])

    expect(result[0]).toBe(rows[0])
    expect(result[1]?.status).toBe('FAILED')
    expect(result[1]?.issues).toEqual([refusal('STUDENT_NIS_EXISTS')])
  })

  it('leaves the list untouched when nothing failed', () => {
    expect(markFailedRows(rows, decisions, [])).toBe(rows)
  })

  it('ignores an out-of-range index rather than throwing', () => {
    expect(
      markFailedRows(rows, decisions, [{ index: 9, error: refusal('BOOM') }]),
    ).toBe(rows)
  })

  it('marks multiple rows with offset indices across batches', () => {
    const result = markFailedRows(rows, decisions, [
      { index: 0, error: refusal('FIRST') },
      { index: 1, error: refusal('SECOND') },
    ])

    expect(result.map((row) => row.issues)).toEqual([
      [refusal('FIRST')],
      [refusal('SECOND')],
    ])
  })
})
