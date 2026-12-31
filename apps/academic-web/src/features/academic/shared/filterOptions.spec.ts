import { expect, it } from 'vitest'
import { academicYearFilterOptions } from './filterOptions'

it('uses the active year as the default without duplicating it', () => {
  const years = [
    { id: 'new', name: '2026/2027', isActive: true },
    { id: 'old', name: '2025/2026', isActive: false },
  ]
  expect(academicYearFilterOptions(years)).toEqual([
    { value: '', label: '2026/2027 (Aktif)' },
    { value: 'old', label: '2025/2026' },
  ])
  expect(academicYearFilterOptions(years, 'all')).toContainEqual({
    value: '',
    label: 'Semua Tahun Ajaran',
  })
  expect(academicYearFilterOptions([])).toEqual([
    { value: '', label: 'Semua Tahun Ajaran' },
  ])
})
