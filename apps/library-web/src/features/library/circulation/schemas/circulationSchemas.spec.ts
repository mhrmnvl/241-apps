import { describe, expect, it } from 'vitest'
import { returnByCodeSchema, returnLoanSchema } from './circulationSchemas'

describe('circulationSchemas return forms', () => {
  it('accepts GOOD return when damageFeeRupiah field is unmounted/undefined', async () => {
    const deskResult = await returnByCodeSchema.parse({
      copyCode: 'BK-001',
      returnCondition: 'GOOD',
      notes: '',
    })
    expect(deskResult.errors).toEqual([])
    expect(deskResult.value?.damageFeeRupiah).toBe(0)

    const dialogResult = await returnLoanSchema.parse({
      returnCondition: 'GOOD',
      notes: 'Kembali rapi',
    })
    expect(dialogResult.errors).toEqual([])
    expect(dialogResult.value?.damageFeeRupiah).toBe(0)
  })

  it('rejects negative damageFeeRupiah on DAMAGED return', async () => {
    const result = await returnLoanSchema.parse({
      returnCondition: 'DAMAGED',
      damageFeeRupiah: -5000,
      notes: '',
    })
    expect(result.errors.length).toBeGreaterThan(0)
  })
})
