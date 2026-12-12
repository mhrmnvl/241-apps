import { describe, expect, it } from 'vitest'
import type { BillLineItem, FeeTypeItem } from '../../shared/types'
import {
  ACTIVITY_GROUP_LABELS,
  ACTIVITY_GROUP_ORDER,
  classifyActivityGroup,
} from './activityGroup'

function makeItem(overrides: Partial<BillLineItem>): BillLineItem {
  return {
    id: 'item-1',
    billId: 'bill-1',
    payerUserId: 'u-1',
    feeTypeId: 'ft-1',
    fundId: 'fund-1',
    categoryId: 'cat-1',
    receivableCoaId: 'coa-1',
    revenueCoaId: 'coa-2',
    description: 'Biaya',
    periodYear: null,
    periodMonth: null,
    amount: 100000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 0,
    remainingAmount: 100000,
    isVoided: false,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    ...overrides,
  }
}

function makeFeeType(id: string, code: string, name: string): FeeTypeItem {
  return {
    id,
    code,
    name,
    fundId: 'fund-1',
    categoryId: 'cat-1',
    receivableCoaId: 'coa-1',
    revenueCoaId: 'coa-2',
    billingCycle: 'ONE_TIME',
    defaultAmount: 100000,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  }
}

describe('classifyActivityGroup', () => {
  it('classifies PPDB, SPP, LDKS, PAT, ASAS, UJIAN_AKHIR, and LAINNYA by feeType code or fallback description', () => {
    const feeTypesById = new Map<string, FeeTypeItem>([
      [
        'ft-ppdb-1',
        makeFeeType('ft-ppdb-1', 'PPDB_PENDAFTARAN', 'Pendaftaran PPDB'),
      ],
      ['ft-ppdb-2', makeFeeType('ft-ppdb-2', 'PPDB_TAARUF', "Ta'aruf PPDB")],
      ['ft-spp', makeFeeType('ft-spp', 'SPP_BULANAN', 'SPP Bulanan')],
      ['ft-ldks', makeFeeType('ft-ldks', 'LDKS', 'LDKS')],
      ['ft-pat', makeFeeType('ft-pat', 'PAT', 'PAT (Penilaian Akhir Tahun)')],
      ['ft-asas', makeFeeType('ft-asas', 'ASAS', 'ASAS')],
      ['ft-ua', makeFeeType('ft-ua', 'UJIAN_AKHIR', 'Ujian Akhir')],
      ['ft-other', makeFeeType('ft-other', 'UJIAN', 'Biaya Ujian Semester')],
    ])

    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-ppdb-1' }), feeTypesById),
    ).toBe('PPDB')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-ppdb-2' }), feeTypesById),
    ).toBe('PPDB')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-spp' }), feeTypesById),
    ).toBe('SPP')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-ldks' }), feeTypesById),
    ).toBe('LDKS')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-pat' }), feeTypesById),
    ).toBe('PAT')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-asas' }), feeTypesById),
    ).toBe('ASAS')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-ua' }), feeTypesById),
    ).toBe('UJIAN_AKHIR')
    expect(
      classifyActivityGroup(makeItem({ feeTypeId: 'ft-other' }), feeTypesById),
    ).toBe('LAINNYA')

    const emptyMap = new Map<string, FeeTypeItem>()
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Uang Gedung PPDB' }),
        emptyMap,
      ),
    ).toBe('PPDB')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'SPP Desember 2026' }),
        emptyMap,
      ),
    ).toBe('SPP')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Kegiatan LDKS 2026' }),
        emptyMap,
      ),
    ).toBe('LDKS')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Biaya PAT Genap' }),
        emptyMap,
      ),
    ).toBe('PAT')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Biaya ASAS Ganjil' }),
        emptyMap,
      ),
    ).toBe('ASAS')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Ujian Akhir Madrasah' }),
        emptyMap,
      ),
    ).toBe('UJIAN_AKHIR')
    expect(
      classifyActivityGroup(
        makeItem({ feeTypeId: 'unknown', description: 'Sumbangan Khusus' }),
        emptyMap,
      ),
    ).toBe('LAINNYA')

    expect(ACTIVITY_GROUP_ORDER).toEqual([
      'PPDB',
      'SPP',
      'LDKS',
      'PAT',
      'ASAS',
      'UJIAN_AKHIR',
      'LAINNYA',
    ])
    expect(ACTIVITY_GROUP_LABELS.UJIAN_AKHIR).toBe('Ujian Akhir')
  })
})
