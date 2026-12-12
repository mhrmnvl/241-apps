import { describe, expect, it } from 'vitest'
import { z } from 'zod'
import { indonesianErrorMap, installZodErrorMap } from './zodErrorMap'

function firstMessage(schema: z.ZodType, value: unknown) {
  const result = schema.safeParse(value, { error: indonesianErrorMap })
  return result.success ? null : result.error.issues[0]?.message
}

describe('indonesianErrorMap', () => {
  it('translates missing and empty values into Indonesian', () => {
    expect(firstMessage(z.string(), undefined)).toBe('Wajib diisi')
    expect(firstMessage(z.string(), null)).toBe('Wajib diisi')
    expect(firstMessage(z.string().min(1), '')).toBe('Wajib diisi')
    expect(firstMessage(z.array(z.string()).min(1), [])).toBe('Wajib diisi')
  })

  it('translates length and numeric bounds', () => {
    expect(firstMessage(z.string().min(8), 'abc')).toBe('Minimal 8 karakter')
    expect(firstMessage(z.string().max(3), 'abcd')).toBe('Maksimal 3 karakter')
    expect(firstMessage(z.number().min(2), 1)).toBe('Minimal 2')
    expect(firstMessage(z.number().max(5), 6)).toBe('Maksimal 5')
  })

  it('translates wrong type, email format, and invalid enum values', () => {
    expect(firstMessage(z.number(), 'x')).toBe('Isian tidak valid')
    expect(firstMessage(z.email(), 'x')).toBe('Format email tidak valid')
    expect(firstMessage(z.enum(['NEW', 'TRANSFER']), 'OTHER')).toBe(
      'Pilihan tidak valid',
    )
  })

  it('preserves explicit schema messages and installs globally via Zod 4 config', () => {
    expect(firstMessage(z.string().min(1, 'Nama wajib diisi'), '')).toBe(
      'Nama wajib diisi',
    )
    installZodErrorMap()
    const parsed = z.string().min(4).safeParse('ab')
    expect(parsed.success).toBe(false)
    if (!parsed.success) {
      expect(parsed.error.issues[0]?.message).toBe('Minimal 4 karakter')
    }
  })
})
