import { describe, expect, it } from 'vitest'
import {
  addErrorSentences,
  errorSentence,
  refusalSentence,
} from './error-sentences'

addErrorSentences({
  CLASS_FULL: 'Kelas {name} sudah penuh ({capacity} siswa).',
  OVER_BUDGET: 'Melebihi anggaran sebesar {overage:money}.',
  PERIOD_CLOSED: 'Periode {date:date} sudah ditutup.',
  FORMAT: 'Berkas harus {allowed:or}.',
  CLASSES_EXIST: 'Kelas sudah ada: {names}.',
  STATUS_LOCKED: 'Data {status} tidak dapat diubah.',
  SEATS_SHORT: 'Kapasitas tidak cukup. {classes:item}',
  INVALID_ROW: 'Baris ke-{row} tidak valid. {issues:refusal}',
  'item.classes': '{code} kurang {missing} kursi.',
  'field.categoryName': 'Nama kategori',
  'status.DRAFT': 'berstatus draf',
})

describe('errorSentence', () => {
  it('fills the values of a sentence', () => {
    expect(errorSentence('CLASS_FULL', { name: 'VII-A', capacity: 32 })).toBe(
      'Kelas VII-A sudah penuh (32 siswa).',
    )
    expect(errorSentence('CLASSES_EXIST', { names: ['VII-A', 'VII-B'] })).toBe(
      'Kelas sudah ada: VII-A, VII-B.',
    )
  })

  it('shows a dash for an empty list', () => {
    expect(errorSentence('CLASSES_EXIST', { names: [] })).toBe(
      'Kelas sudah ada: -.',
    )
  })

  it('shows money, dates and choices the way the screens do', () => {
    expect(errorSentence('OVER_BUDGET', { overage: 1500000 })).toMatch(
      /^Melebihi anggaran sebesar Rp\s?1\.500\.000\.$/,
    )
    expect(errorSentence('PERIOD_CLOSED', { date: '2026-12-22' })).toBe(
      'Periode 22 Des 2026 sudah ditutup.',
    )
    expect(errorSentence('FORMAT', { allowed: ['JPG', 'PNG', 'PDF'] })).toBe(
      'Berkas harus JPG, PNG, atau PDF.',
    )
  })

  it('writes limits with a decimal comma and years without a separator', () => {
    expect(
      errorSentence('FIELD_OUT_OF_RANGE', {
        field: 'points',
        min: 0.25,
        max: 100,
      }),
    ).toBe('points harus antara 0,25 hingga 100.')
    expect(
      errorSentence('FIELD_OUT_OF_RANGE', {
        field: 'year',
        min: 2000,
        max: 2100,
      }),
    ).toBe('Tahun harus antara 2000 hingga 2100.')
  })

  it('names a field or a status by its label', () => {
    expect(errorSentence('FIELD_REQUIRED', { field: 'categoryName' })).toBe(
      'Nama kategori wajib diisi.',
    )
    expect(errorSentence('STATUS_LOCKED', { status: 'DRAFT' })).toBe(
      'Data berstatus draf tidak dapat diubah.',
    )
    expect(errorSentence('STATUS_LOCKED', { status: 'OTHER' })).toBe(
      'Data OTHER tidak dapat diubah.',
    )
  })

  it('writes a sentence for each item of a list', () => {
    expect(
      errorSentence('SEATS_SHORT', {
        classes: [
          { code: 'VII-A', missing: 3 },
          { code: 'VII-B', missing: 1 },
        ],
      }),
    ).toBe('Kapasitas tidak cukup. VII-A kurang 3 kursi. VII-B kurang 1 kursi.')
    expect(
      errorSentence('INVALID_ROW', {
        row: 2,
        issues: [
          {
            code: 'FIELD_REQUIRED',
            message: 'Field required',
            data: { field: 'categoryName' },
          },
          { code: 'UNKNOWN', message: 'Unknown', data: {} },
        ],
      }),
    ).toBe('Baris ke-2 tidak valid. Nama kategori wajib diisi. Unknown')
  })

  it('shows the service message for a refusal without a sentence', () => {
    const refusal = { code: 'UNKNOWN', message: 'Unknown', data: {} }
    expect(refusalSentence(refusal)).toBe('Unknown')
    expect(
      refusalSentence({
        ...refusal,
        code: 'CLASS_FULL',
        data: { name: 'VII-A', capacity: 32 },
      }),
    ).toBe('Kelas VII-A sudah penuh (32 siswa).')
  })

  it('gives nothing for an unknown code or a missing value', () => {
    expect(errorSentence('UNKNOWN', {})).toBeUndefined()
    expect(errorSentence('toString', {})).toBeUndefined()
    expect(errorSentence('CLASS_FULL', { name: 'VII-A' })).toBeUndefined()
    expect(
      errorSentence('CLASS_FULL', { name: 'VII-A', capacity: null }),
    ).toBeUndefined()
  })
})
