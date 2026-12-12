import { describe, expect, it } from 'vitest'
import { formatSize } from './formatSize'
import { isValidExcelFile } from './isValidExcelFile'
import { isWithinUploadLimit, MAX_UPLOAD_BYTES } from './isWithinUploadLimit'

describe('import-export logic', () => {
  it('formats byte sizes cleanly', () => {
    expect(formatSize(0)).toBe('0 B')
    expect(formatSize(1024)).toBe('1 KB')
    expect(formatSize(1024 * 1024 * 2.5)).toBe('2.5 MB')
  })

  it('accepts only .xlsx files or official spreadsheet MIME', () => {
    const validByName = new File(['x'], 'pegawai.xlsx', { type: '' })
    const validByMime = new File(['x'], 'upload', {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    })
    const invalid = new File(['x'], 'pegawai.csv', { type: 'text/csv' })
    expect(isValidExcelFile(validByName)).toBe(true)
    expect(isValidExcelFile(validByMime)).toBe(true)
    expect(isValidExcelFile(invalid)).toBe(false)
  })

  it('enforces the 5 MiB upload size limit', () => {
    expect(MAX_UPLOAD_BYTES).toBe(5 * 1024 * 1024)
    expect(isWithinUploadLimit({ size: MAX_UPLOAD_BYTES } as File)).toBe(true)
    expect(isWithinUploadLimit({ size: MAX_UPLOAD_BYTES + 1 } as File)).toBe(
      false,
    )
  })
})
