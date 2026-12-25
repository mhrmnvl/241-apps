import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { describe, expect, it } from 'vitest'
import type { InventoryStatus } from '../../reference-data/types'
import type { InventoryLoan } from '../types'
import {
  buildReturnLoanInput,
  createLoanSchema,
  resolveLoanStatusBadge,
} from './circulationSchemas'

const STATUSES: InventoryStatus[] = [
  {
    id: 'st-approved',
    code: 'LOAN_APPROVED',
    name: 'Disetujui',
    allowTransactions: false,
    systemKey: 'LOAN_APPROVED',
    createdAt: '2026-01-01T00:00:00Z',
  },
  {
    id: 'st-pending',
    code: 'LOAN_PENDING',
    name: 'Menunggu',
    allowTransactions: false,
    systemKey: 'LOAN_PENDING',
    createdAt: '2026-01-01T00:00:00Z',
  },
  {
    id: 'st-rejected',
    code: 'LOAN_REJECTED',
    name: 'Ditolak',
    allowTransactions: false,
    systemKey: 'LOAN_REJECTED',
    createdAt: '2026-01-01T00:00:00Z',
  },
  {
    id: 'st-returned',
    code: 'LOAN_RETURNED',
    name: 'Dikembalikan',
    allowTransactions: false,
    systemKey: 'LOAN_RETURNED',
    createdAt: '2026-01-01T00:00:00Z',
  },
]

function makeLoan(overrides: Partial<InventoryLoan> = {}): InventoryLoan {
  return {
    id: 'loan-1',
    loanNumber: 'LN-2026-001',
    requesterId: 'req-1',
    expectedReturnDate: '2026-04-20',
    actualReturnDate: null,
    purpose: 'Praktikum IPA',
    statusId: 'st-approved',
    workflowInstanceId: null,
    createdAt: '2026-04-10T00:00:00Z',
    updatedAt: '2026-04-10T00:00:00Z',
    items: [],
    status: STATUSES[0],
    ...overrides,
  }
}

describe('circulationSchemas', () => {
  it('validates createLoanSchema purpose length and return date', () => {
    const today = todayWib()
    const accepts = (purpose: string, expectedReturnDate: string) =>
      createLoanSchema.safeParse({ purpose, expectedReturnDate }).success

    expect(accepts('Kegiatan Lomba', today)).toBe(true)
    expect(accepts('a'.repeat(500), today)).toBe(true)
    expect(accepts('a'.repeat(501), today)).toBe(false)
    expect(accepts('   ', today)).toBe(false)
    expect(accepts('Kegiatan Lomba', '')).toBe(false)
    expect(accepts('Kegiatan Lomba', '2020-01-01')).toBe(false)
  })

  it('validates return loan items and strips blank notes to undefined', () => {
    const missingCondition = buildReturnLoanInput([
      { unitId: 'u-1', returnedConditionId: '', notes: 'Baik' },
    ])
    expect(missingCondition.ok).toBe(false)

    const valid = buildReturnLoanInput([
      { unitId: 'u-1', returnedConditionId: 'cond-1', notes: '   ' },
      { unitId: 'u-2', returnedConditionId: 'cond-2', notes: ' Lecet ringan ' },
    ])
    expect(valid).toEqual({
      ok: true,
      payload: {
        items: [
          {
            unitId: 'u-1',
            returnedConditionId: 'cond-1',
            notes: undefined,
          },
          {
            unitId: 'u-2',
            returnedConditionId: 'cond-2',
            notes: 'Lecet ringan',
          },
        ],
      },
    })
  })

  it('resolves loan badge variant and returnability with and without metadata', () => {
    expect(resolveLoanStatusBadge(makeLoan(), STATUSES)).toEqual({
      label: 'Disetujui',
      variant: 'default',
      isReturnable: true,
    })

    expect(
      resolveLoanStatusBadge(
        makeLoan({ statusId: 'st-pending', status: null }),
        STATUSES,
      ),
    ).toEqual({
      label: 'Menunggu',
      variant: 'secondary',
      isReturnable: false,
    })

    expect(
      resolveLoanStatusBadge(
        makeLoan({ statusId: 'st-rejected', status: STATUSES[2] }),
        [],
      ),
    ).toEqual({
      label: 'Ditolak',
      variant: 'destructive',
      isReturnable: false,
    })

    expect(
      resolveLoanStatusBadge(
        makeLoan({ statusId: 'st-returned', status: STATUSES[3] }),
        [],
      ),
    ).toEqual({
      label: 'Dikembalikan',
      variant: 'outline',
      isReturnable: false,
    })
  })
})
