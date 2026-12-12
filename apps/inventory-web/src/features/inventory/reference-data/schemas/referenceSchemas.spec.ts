import { describe, expect, it } from 'vitest'
import {
  buildCategoryCreatePayload,
  buildCategoryUpdatePayload,
  buildConditionCreatePayload,
  buildConditionUpdatePayload,
  buildFundingSourceCreatePayload,
  buildFundingSourceUpdatePayload,
  buildLocationCreatePayload,
  buildLocationUpdatePayload,
  buildStatusCreatePayload,
  buildStatusUpdatePayload,
  categoryFormSchema,
  conditionFormSchema,
  fundingSourceFormSchema,
  locationFormSchema,
  STATUS_NONE_VALUE,
  statusFormSchema,
  statusProtectionState,
} from './referenceSchemas'
import type { InventoryStatus } from '../types'

function makeStatus(overrides: Partial<InventoryStatus> = {}): InventoryStatus {
  return {
    id: 'st-1',
    code: 'CUSTOM',
    name: 'Kustom',
    allowTransactions: true,
    systemKey: null,
    createdAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

describe('referenceSchemas validation', () => {
  it('validates category fields and depreciation bounds', () => {
    expect(
      categoryFormSchema.safeParse({
        code: 'ELK',
        name: 'Elektronik',
        depreciationRatePercent: 25,
      }).success,
    ).toBe(true)

    expect(
      categoryFormSchema.safeParse({
        code: '',
        name: 'Elektronik',
        depreciationRatePercent: 25,
      }).success,
    ).toBe(false)

    expect(
      categoryFormSchema.safeParse({
        code: 'ELK',
        name: 'Elektronik',
        depreciationRatePercent: 101,
      }).success,
    ).toBe(false)

    expect(
      categoryFormSchema.safeParse({
        code: 'ELK',
        name: 'Elektronik',
        depreciationRatePercent: -1,
      }).success,
    ).toBe(false)
  })

  it('validates funding source, location, condition, and status schemas', () => {
    expect(
      fundingSourceFormSchema.safeParse({
        code: 'BOS',
        name: 'Dana BOS',
        description: '',
      }).success,
    ).toBe(true)
    expect(
      locationFormSchema.safeParse({
        code: 'LAB-1',
        name: 'Lab Komputer',
        building: '',
        room: '',
        rack: '',
        description: '',
      }).success,
    ).toBe(true)
    expect(
      conditionFormSchema.safeParse({
        code: 'BAIK',
        name: 'Baik',
        isUsable: true,
      }).success,
    ).toBe(true)
    expect(
      statusFormSchema.safeParse({
        code: 'TERSEDIA',
        name: 'Tersedia',
        allowTransactions: true,
        systemKey: STATUS_NONE_VALUE,
      }).success,
    ).toBe(true)
  })
})

describe('referenceSchemas PatchField payload builders', () => {
  it('clears optional location and funding source fields with explicit null on update', () => {
    const locUpdate = buildLocationUpdatePayload({
      code: 'LAB-1',
      name: '  Lab Komputer  ',
      building: '',
      room: '   ',
      rack: '',
      description: '  ',
    })
    expect(locUpdate).toEqual({
      name: 'Lab Komputer',
      building: null,
      room: null,
      rack: null,
      description: null,
    })
    expect('code' in locUpdate).toBe(false)

    const locCreate = buildLocationCreatePayload({
      code: ' LAB-1 ',
      name: ' Lab Komputer ',
      building: '',
      room: '101',
      rack: '  ',
      description: '',
    })
    expect(locCreate).toEqual({
      code: 'LAB-1',
      name: 'Lab Komputer',
      building: null,
      room: '101',
      rack: null,
      description: null,
    })

    expect(
      buildFundingSourceUpdatePayload({
        code: 'BOS',
        name: ' Dana BOS ',
        description: '  ',
      }),
    ).toEqual({
      name: 'Dana BOS',
      description: null,
    })

    expect(
      buildFundingSourceCreatePayload({
        code: ' BOS ',
        name: ' Dana BOS ',
        description: '',
      }),
    ).toEqual({
      code: 'BOS',
      name: 'Dana BOS',
      description: null,
    })

    expect(
      buildCategoryCreatePayload({
        code: ' ELK ',
        name: ' Elektronik ',
        depreciationRatePercent: 10,
      }),
    ).toEqual({
      code: 'ELK',
      name: 'Elektronik',
      depreciationRatePercent: 10,
    })

    expect(
      buildCategoryUpdatePayload({
        code: 'ELK',
        name: ' Elektronik Baru ',
        depreciationRatePercent: 12.5,
      }),
    ).toEqual({
      name: 'Elektronik Baru',
      depreciationRatePercent: 12.5,
    })

    expect(
      buildConditionCreatePayload({
        code: ' RUSAK ',
        name: ' Rusak Berat ',
        isUsable: false,
      }),
    ).toEqual({
      code: 'RUSAK',
      name: 'Rusak Berat',
      isUsable: false,
    })

    expect(
      buildConditionUpdatePayload({
        code: 'RUSAK',
        name: ' Rusak Ringan ',
        isUsable: true,
      }),
    ).toEqual({
      name: 'Rusak Ringan',
      isUsable: true,
    })
  })

  it('protects system statuses on edit and delete', () => {
    expect(statusProtectionState(makeStatus({ systemKey: 'LOANED' }))).toEqual({
      systemKeyLocked: true,
      allowTransactionsLocked: true,
      canDelete: false,
    })

    expect(
      statusProtectionState(makeStatus({ systemKey: 'AVAILABLE' })),
    ).toEqual({
      systemKeyLocked: true,
      allowTransactionsLocked: false,
      canDelete: false,
    })

    expect(statusProtectionState(makeStatus({ systemKey: null }))).toEqual({
      systemKeyLocked: false,
      allowTransactionsLocked: false,
      canDelete: true,
    })

    expect(statusProtectionState(null)).toEqual({
      systemKeyLocked: false,
      allowTransactionsLocked: false,
      canDelete: true,
    })
  })

  it('omits locked status fields on update and clears custom systemKey to null', () => {
    const loaned = makeStatus({
      systemKey: 'LOANED',
      allowTransactions: false,
    })
    const loanedUpdate = buildStatusUpdatePayload(
      {
        code: 'DIPINJAM',
        name: ' Sedang Dipinjam ',
        allowTransactions: true,
        systemKey: STATUS_NONE_VALUE,
      },
      loaned,
    )
    expect(loanedUpdate).toEqual({
      name: 'Sedang Dipinjam',
    })

    const available = makeStatus({
      systemKey: 'AVAILABLE',
      allowTransactions: true,
    })
    const availableUpdate = buildStatusUpdatePayload(
      {
        code: 'TERSEDIA',
        name: ' Tersedia ',
        allowTransactions: false,
        systemKey: STATUS_NONE_VALUE,
      },
      available,
    )
    expect(availableUpdate).toEqual({
      name: 'Tersedia',
      allowTransactions: false,
    })

    const custom = makeStatus({ systemKey: null })
    const customUpdate = buildStatusUpdatePayload(
      {
        code: 'KUSTOM',
        name: ' Kustom Baru ',
        allowTransactions: false,
        systemKey: STATUS_NONE_VALUE,
      },
      custom,
    )
    expect(customUpdate).toEqual({
      name: 'Kustom Baru',
      allowTransactions: false,
      systemKey: null,
    })

    const created = buildStatusCreatePayload({
      code: ' BARU ',
      name: ' Status Baru ',
      allowTransactions: true,
      systemKey: 'AVAILABLE',
    })
    expect(created).toEqual({
      code: 'BARU',
      name: 'Status Baru',
      allowTransactions: true,
      systemKey: 'AVAILABLE',
    })
  })
})
