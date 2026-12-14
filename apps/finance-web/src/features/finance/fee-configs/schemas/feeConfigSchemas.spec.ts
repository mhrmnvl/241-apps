import { describe, expect, it } from 'vitest'
import { concessionZodSchema } from './feeConfigSchemas'

const baseInput = {
  payerKind: 'STUDENT' as const,
  userId: 'user-stu-1',
  feeTypeId: 'ft-spp',
  discountType: 'PERCENTAGE' as const,
  discountValue: 25,
  effectiveFrom: '2026-12-01',
  effectiveTo: '',
  reason: 'Beasiswa Tahfidz',
  isActive: true,
}

describe('concessionZodSchema', () => {
  it('accepts positive integer discountValue for PERCENTAGE and FIXED_AMOUNT', () => {
    expect(concessionZodSchema.safeParse(baseInput).success).toBe(true)
    expect(
      concessionZodSchema.safeParse({
        ...baseInput,
        discountType: 'FIXED_AMOUNT',
        discountValue: 50000,
      }).success,
    ).toBe(true)
  })

  it('rejects decimal discountValue to match Rust BIGINT contract', () => {
    const pctResult = concessionZodSchema.safeParse({
      ...baseInput,
      discountType: 'PERCENTAGE',
      discountValue: 12.5,
    })
    expect(pctResult.success).toBe(false)

    const fixedResult = concessionZodSchema.safeParse({
      ...baseInput,
      discountType: 'FIXED_AMOUNT',
      discountValue: 50000.75,
    })
    expect(fixedResult.success).toBe(false)
  })

  it('rejects percentage above 100 and effectiveTo earlier than effectiveFrom', () => {
    expect(
      concessionZodSchema.safeParse({
        ...baseInput,
        discountType: 'PERCENTAGE',
        discountValue: 101,
      }).success,
    ).toBe(false)

    expect(
      concessionZodSchema.safeParse({
        ...baseInput,
        effectiveFrom: '2026-12-10',
        effectiveTo: '2026-12-01',
      }).success,
    ).toBe(false)
  })
})
