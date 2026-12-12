import { z } from 'zod'

export const indonesianErrorMap: z.core.$ZodErrorMap = (issue) => {
  if (issue.code === 'invalid_type') {
    if (issue.input === undefined || issue.input === null) return 'Wajib diisi'
    return 'Isian tidak valid'
  }
  if (issue.code === 'too_small') {
    if (issue.origin === 'string') {
      if (issue.minimum === 1) return 'Wajib diisi'
      return `Minimal ${String(issue.minimum)} karakter`
    }
    if (issue.origin === 'array') {
      if (issue.minimum === 1) return 'Wajib diisi'
      return `Minimal ${String(issue.minimum)} item`
    }
    return `Minimal ${String(issue.minimum)}`
  }
  if (issue.code === 'too_big') {
    if (issue.origin === 'string') {
      return `Maksimal ${String(issue.maximum)} karakter`
    }
    if (issue.origin === 'array') {
      return `Maksimal ${String(issue.maximum)} item`
    }
    return `Maksimal ${String(issue.maximum)}`
  }
  if (issue.code === 'invalid_format') {
    if (issue.format === 'email') return 'Format email tidak valid'
    return 'Format tidak valid'
  }
  if (issue.code === 'invalid_value') {
    return 'Pilihan tidak valid'
  }
  return undefined
}

export function installZodErrorMap(): void {
  z.config({ customError: indonesianErrorMap })
}
