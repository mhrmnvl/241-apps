import { describe, expect, it } from 'vitest'
import {
  documentSummaryText,
  formatDate,
  formatDateRange,
  formatDateTime,
  formatFileSize,
  formatIDR,
  formatJakartaDate,
  imageFileError,
  isWaveClosed,
  jakartaDaysUntil,
  jakartaToday,
  normalizePhone,
  pdfFileError,
  presentValue,
  standardDocumentFileName,
} from './format'

describe('admission format utilities', () => {
  it('formats IDR integers with Indonesian currency format', () => {
    expect(formatIDR(0)).toMatch(/^Rp\s?0$/)
    expect(formatIDR(150000)).toMatch(/^Rp\s?150\.000$/)
  })

  it('formats dates and datetimes in Indonesian locale', () => {
    expect(formatDate(null)).toBe('-')
    expect(formatDate(undefined)).toBe('-')
    expect(formatDate('2026-10-15T00:00:00Z')).toContain('2026')
    expect(formatJakartaDate('2026-10-15T18:00:00Z')).toContain('16')
    expect(formatDateTime(null)).toBe('-')
    expect(formatDateTime('2026-10-15T03:30:00Z')).toContain('2026')
    expect(formatDateRange('2026-10-01', '2026-10-15')).toContain('–')
  })

  it('computes Jakarta today, days until, and closed wave checks', () => {
    const now = new Date('2026-10-15T18:00:00Z')
    expect(jakartaToday(now)).toBe('2026-10-16')
    expect(jakartaDaysUntil('2026-10-18T00:00:00Z', now)).toBe(2)
    expect(isWaveClosed('2026-10-15', now)).toBe(true)
    expect(isWaveClosed('2026-10-16', now)).toBe(false)
    expect(isWaveClosed(null, now)).toBe(false)
  })

  it('formats file sizes cleanly', () => {
    expect(formatFileSize(512)).toBe('512 B')
    expect(formatFileSize(2048)).toBe('2 KB')
    expect(formatFileSize(1.5 * 1024 * 1024)).toBe('1,5 MB')
  })

  it('normalizes phone strings by stripping spaces and hyphens', () => {
    expect(normalizePhone('0812-3456 7890')).toBe('081234567890')
    expect(normalizePhone('+62 812-3456-7890')).toBe('+6281234567890')
  })

  it('formats empty display values, document summaries, and standard names', () => {
    expect(presentValue(null)).toBe('Belum diisi')
    expect(presentValue(' - ')).toBe('Belum diisi')
    expect(presentValue('Ahmad')).toBe('Ahmad')
    expect(
      documentSummaryText({
        approved: 2,
        rejected: 1,
        pending: 0,
        missing: 1,
        total: 4,
      }),
    ).toBe('2 disetujui · 1 ditolak · 1 belum diunggah dari 4 berkas')
    expect(standardDocumentFileName('Kartu Keluarga', 'Ahmad', 'kk.pdf')).toBe(
      'Kartu Keluarga - Ahmad.pdf',
    )
  })

  it('validates PDF and image upload files', () => {
    const emptyPdf = new File([], 'empty.pdf', { type: 'application/pdf' })
    expect(pdfFileError(emptyPdf)).toBe('Berkas kosong.')

    const txtFile = new File(['abc'], 'note.txt', { type: 'text/plain' })
    expect(pdfFileError(txtFile)).toBe('Berkas harus PDF.')
    expect(imageFileError(txtFile)).toBe('Gambar harus JPG, PNG, atau WebP.')

    const validWebp = new File(['img'], 'photo.webp', { type: 'image/webp' })
    expect(imageFileError(validWebp)).toBeNull()
  })
})
