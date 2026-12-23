import { describe, expect, it } from 'vitest'
import type { ImportPreviewRow } from '../types'
import { buildResolveDecisions } from './buildResolveDecisions'

interface Row {
  name: string
}

describe('buildResolveDecisions', () => {
  it('includes SUCCESS rows as update decisions', () => {
    const rows: ImportPreviewRow<Row>[] = [
      { row: 1, status: 'SUCCESS', data: { name: 'A' } },
    ]

    expect(buildResolveDecisions(rows, {})).toEqual([
      { existingId: undefined, action: 'update', data: { name: 'A' } },
    ])
  })

  it('follows the per-row action for CONFLICT rows with an existingId', () => {
    const rows: ImportPreviewRow<Row>[] = [
      { row: 1, status: 'CONFLICT', existingId: 'id-1', data: { name: 'A' } },
    ]

    expect(buildResolveDecisions(rows, { 1: 'skip' })).toEqual([
      { existingId: 'id-1', action: 'skip', data: { name: 'A' } },
    ])
  })

  it('defaults a CONFLICT row with no recorded action to skip', () => {
    const rows: ImportPreviewRow<Row>[] = [
      { row: 1, status: 'CONFLICT', existingId: 'id-1', data: { name: 'A' } },
    ]

    expect(buildResolveDecisions(rows, {})).toEqual([
      { existingId: 'id-1', action: 'skip', data: { name: 'A' } },
    ])
  })

  it('drops FAILED rows', () => {
    const rows: ImportPreviewRow<Row>[] = [
      { row: 1, status: 'FAILED', error: 'boom' },
    ]

    expect(buildResolveDecisions(rows, {})).toEqual([])
  })

  it('keeps a CONFLICT row without an existingId and honors its action', () => {
    const rows: ImportPreviewRow<Row>[] = [
      { row: 1, status: 'CONFLICT', data: { name: 'A' } },
    ]

    expect(buildResolveDecisions(rows, { 1: 'update' })).toEqual([
      { existingId: undefined, action: 'update', data: { name: 'A' } },
    ])
  })
})
