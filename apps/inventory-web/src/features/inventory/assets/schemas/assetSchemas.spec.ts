import { describe, expect, it } from 'vitest'
import type { InventoryStatus } from '../../reference-data/types'
import type { InventoryAsset, InventoryAssetUnit } from '../types'
import {
  countAvailableUnits,
  filterAssignableStatuses,
  resolveNewUnitDefaults,
} from '../logic/unitHelpers'
import {
  ASSET_NONE_FUNDING_VALUE,
  buildAssetCreatePayload,
  buildAssetUpdatePayload,
  buildUnitUpdatePayload,
  createAssetSchema,
  unitEditSchema,
  updateAssetSchema,
} from './assetSchemas'

const STATUSES: InventoryStatus[] = [
  {
    id: 'st-avail',
    code: 'AVAILABLE',
    name: 'Tersedia',
    allowTransactions: true,
    systemKey: 'AVAILABLE',
    createdAt: '2026-01-01T00:00:00Z',
  },
  {
    id: 'st-loaned',
    code: 'LOANED',
    name: 'Dipinjam',
    allowTransactions: false,
    systemKey: 'LOANED',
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
    id: 'st-damaged',
    code: 'RUSAK',
    name: 'Rusak',
    allowTransactions: false,
    systemKey: null,
    createdAt: '2026-01-01T00:00:00Z',
  },
]

function makeUnit(
  overrides: Partial<InventoryAssetUnit> = {},
): InventoryAssetUnit {
  return {
    id: 'u-1',
    assetId: 'a-1',
    unitNumber: 'AST-ELK/2026/001-01',
    barcode: 'BC-01',
    currentBookValue: 1000000,
    conditionId: 'cond-1',
    statusId: 'st-avail',
    locationId: 'loc-1',
    custodianId: null,
    notes: null,
    version: 1,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    status: { id: 'st-avail', code: 'AVAILABLE', name: 'Tersedia' },
    ...overrides,
  }
}

function makeAsset(units: InventoryAssetUnit[]): InventoryAsset {
  return {
    id: 'a-1',
    assetNumber: 'AST-ELK/2026/001',
    name: 'Laptop Lab',
    categoryId: 'cat-1',
    fundingSourceId: null,
    brand: null,
    model: null,
    purchaseDate: '2026-01-15',
    purchasePrice: 5000000,
    usefulLifeMonths: 0,
    notes: null,
    imageUrl: null,
    version: 1,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    units,
    _count: { units: units.length },
  }
}

describe('assetSchemas and payload builders', () => {
  it('validates create vs update schemas strictly', () => {
    expect(
      createAssetSchema.safeParse({
        name: 'Laptop',
        categoryId: 'cat-1',
        brand: '',
        model: '',
        purchaseDate: '2026-02-01',
        purchasePrice: 4500000,
        fundingSourceId: ASSET_NONE_FUNDING_VALUE,
        quantity: 2,
        locationId: 'loc-1',
        statusId: 'st-avail',
        conditionId: 'cond-1',
        notes: '',
      }).success,
    ).toBe(true)

    expect(
      createAssetSchema.safeParse({
        name: 'Laptop',
        categoryId: 'cat-1',
        purchaseDate: '2026-02-01',
        purchasePrice: 4500000,
        quantity: 0,
        locationId: 'loc-1',
        statusId: 'st-avail',
        conditionId: 'cond-1',
      }).success,
    ).toBe(false)

    expect(
      updateAssetSchema.safeParse({
        name: 'Laptop Baru',
        categoryId: 'cat-1',
        brand: '',
        model: '',
        purchaseDate: '2026-02-01',
        purchasePrice: 4500000,
        fundingSourceId: ASSET_NONE_FUNDING_VALUE,
        notes: '',
      }).success,
    ).toBe(true)

    expect(
      createAssetSchema.safeParse({
        name: 'Laptop',
        categoryId: 'cat-1',
        purchaseDate: '2026-02-01',
        purchasePrice: '',
        quantity: 1,
        locationId: 'loc-1',
        statusId: 'st-avail',
        conditionId: 'cond-1',
      }).success,
    ).toBe(false)

    expect(
      updateAssetSchema.safeParse({
        name: 'Laptop Baru',
        categoryId: 'cat-1',
        purchaseDate: '2026-02-01',
        purchasePrice: '',
      }).success,
    ).toBe(false)

    expect(
      updateAssetSchema.safeParse({
        name: 'Laptop Hibah',
        categoryId: 'cat-1',
        purchaseDate: '2026-02-01',
        purchasePrice: 0,
      }).success,
    ).toBe(true)
  })

  it('builds UpdateAssetInput with explicit null clearing and zero create-only fields', () => {
    const payload = buildAssetUpdatePayload({
      name: '  Laptop Baru  ',
      categoryId: 'cat-1',
      brand: '  ',
      model: '',
      purchaseDate: '2026-02-01',
      purchasePrice: 4500000,
      fundingSourceId: ASSET_NONE_FUNDING_VALUE,
      notes: '   ',
    })
    expect(payload).toEqual({
      name: 'Laptop Baru',
      categoryId: 'cat-1',
      brand: null,
      model: null,
      purchaseDate: '2026-02-01',
      purchasePrice: 4500000,
      fundingSourceId: null,
      notes: null,
    })
    expect('quantity' in payload).toBe(false)
    expect('locationId' in payload).toBe(false)

    const createPayload = buildAssetCreatePayload({
      name: ' Laptop ',
      categoryId: 'cat-1',
      brand: '',
      model: 'ThinkPad',
      purchaseDate: '2026-02-01',
      purchasePrice: 5000000,
      fundingSourceId: 'fs-1',
      quantity: 3,
      locationId: 'loc-1',
      statusId: 'st-avail',
      conditionId: 'cond-1',
      notes: '',
    })
    expect(createPayload).toEqual({
      name: 'Laptop',
      categoryId: 'cat-1',
      brand: null,
      model: 'ThinkPad',
      purchaseDate: '2026-02-01',
      purchasePrice: 5000000,
      fundingSourceId: 'fs-1',
      quantity: 3,
      locationId: 'loc-1',
      statusId: 'st-avail',
      conditionId: 'cond-1',
      notes: null,
    })
  })

  it('omits statusId on locked unit edit and clears blank barcode/notes to null', () => {
    expect(
      unitEditSchema.safeParse({
        conditionId: 'cond-1',
        statusId: 'st-loaned',
        locationId: 'loc-1',
        barcode: '',
        notes: '',
      }).success,
    ).toBe(true)

    const lockedPayload = buildUnitUpdatePayload(
      {
        conditionId: 'cond-1',
        statusId: 'st-avail',
        locationId: 'loc-2',
        barcode: '  ',
        notes: '',
      },
      true,
    )
    expect(lockedPayload).toEqual({
      conditionId: 'cond-1',
      locationId: 'loc-2',
      barcode: null,
      notes: null,
    })
    expect('statusId' in lockedPayload).toBe(false)

    const unlockedPayload = buildUnitUpdatePayload(
      {
        conditionId: 'cond-1',
        statusId: 'st-damaged',
        locationId: 'loc-2',
        barcode: ' BC-99 ',
        notes: ' Perlu cek ',
      },
      false,
    )
    expect(unlockedPayload).toEqual({
      conditionId: 'cond-1',
      statusId: 'st-damaged',
      locationId: 'loc-2',
      barcode: 'BC-99',
      notes: 'Perlu cek',
    })
  })
})

describe('unitHelpers', () => {
  it('filters out loan-managed statuses from assignable options', () => {
    expect(filterAssignableStatuses(STATUSES).map((s) => s.id)).toEqual([
      'st-avail',
      'st-damaged',
    ])
  })

  it('falls back to AVAILABLE status when units[0] is currently loaned', () => {
    const loanedUnit = makeUnit({
      statusId: 'st-loaned',
      conditionId: 'cond-2',
      locationId: 'loc-9',
    })
    expect(resolveNewUnitDefaults(makeAsset([loanedUnit]), STATUSES)).toEqual({
      conditionId: 'cond-2',
      locationId: 'loc-9',
      statusId: 'st-avail',
    })
    expect(resolveNewUnitDefaults(makeAsset([]), STATUSES)).toBeNull()
  })

  it('counts available units using metadata statuses with code fallback', () => {
    const units = [
      makeUnit({ id: 'u-1', statusId: 'st-avail' }),
      makeUnit({
        id: 'u-2',
        statusId: 'st-loaned',
        status: { id: 'st-loaned', code: 'LOANED', name: 'Dipinjam' },
      }),
    ]
    expect(countAvailableUnits(units, STATUSES)).toBe(1)
    expect(countAvailableUnits(units, [])).toBe(1)
  })
})
