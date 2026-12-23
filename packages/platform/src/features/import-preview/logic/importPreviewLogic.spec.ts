import { describe, expect, it } from 'vitest'
import { buildResolveDecisions } from './buildResolveDecisions'
import type { ImportPreviewRow } from '../types'

describe('import-preview logic', () => {
  it('excludes FAILED rows, forces SUCCESS rows to update, and preserves user conflict decisions', () => {
    const rows: ImportPreviewRow<{ name: string }>[] = [
      { row: 2, status: 'SUCCESS', data: { name: 'Baru' } },
      {
        row: 3,
        status: 'CONFLICT',
        existingId: 'emp-1',
        data: { name: 'Update' },
      },
      {
        row: 4,
        status: 'CONFLICT',
        existingId: 'emp-2',
        data: { name: 'Lewati' },
      },
      { row: 5, status: 'FAILED', error: 'Invalid', data: { name: 'Gagal' } },
    ]
    const decisions = buildResolveDecisions(rows, { 3: 'update', 4: 'skip' })
    expect(decisions).toEqual([
      { existingId: undefined, action: 'update', data: { name: 'Baru' } },
      { existingId: 'emp-1', action: 'update', data: { name: 'Update' } },
      { existingId: 'emp-2', action: 'skip', data: { name: 'Lewati' } },
    ])
  })
})
