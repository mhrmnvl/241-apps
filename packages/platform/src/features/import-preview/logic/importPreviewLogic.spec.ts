import { describe, expect, it } from 'vitest'
import { buildResolveDecisions } from './buildResolveDecisions'
import { formatErrorMessage } from './formatErrorMessage'
import { getFieldErrorDetail } from './getFieldErrorDetail'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'

const descriptors: ImportColumnDescriptor[] = [
  { key: 'nik', header: 'NIK', align: 'center', messageLabel: 'NIK' },
  {
    key: 'email',
    header: 'Email',
    align: 'left',
    messageLabel: 'email',
  },
  {
    key: 'birthDate',
    header: 'Tanggal Lahir',
    align: 'center',
    errorAliases: ['birthDate', 'tanggal lahir'],
    messageLabel: 'tanggal lahir',
  },
]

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

  it('localizes validation errors into Indonesian and extracts field-specific detail', () => {
    const formatted = formatErrorMessage(
      'Validation failed: email must be a valid email; birthDate must be a valid ISO 8601 date string',
      descriptors,
    )
    expect(formatted).toContain('Email harus berupa email yang valid')
    expect(formatted).toContain('Tanggal lahir harus berupa tanggal yang valid')
    expect(getFieldErrorDetail(['email'], formatted)).toBe(
      'Email harus berupa email yang valid',
    )
    expect(getFieldErrorDetail(['birthDate', 'tanggal lahir'], formatted)).toBe(
      'Tanggal lahir harus berupa tanggal yang valid',
    )
  })
})
