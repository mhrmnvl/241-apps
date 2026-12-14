import { beforeEach, describe, expect, it, vi } from 'vitest'
import type { StudentBillItem } from '../../shared/types'
import { billsApi } from '../api/billsApi'
import { billsService, MAX_BILL_RECAP_PAGES } from './billsService'

vi.mock('../api/billsApi', () => ({
  billsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    issue: vi.fn(),
    bulkSpp: vi.fn(),
    adjust: vi.fn(),
    void: vi.fn(),
  },
}))

function makeBill(index: number): StudentBillItem {
  return {
    id: `bill-${index}`,
    billNumber: `INV-202612-${String(index).padStart(4, '0')}`,
    payerUserId: `user-${index}`,
    payerKind: 'STUDENT',
    payerNameSnapshot: `Santri ${index}`,
    payerCodeSnapshot: `241${String(index).padStart(3, '0')}`,
    admissionApplicationId: null,
    studentId: `stu-${index}`,
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodYear: 2026,
    periodMonth: 12,
    issueDate: '2026-12-01',
    dueDate: '2026-12-10',
    isOpeningBalance: false,
    feePackageId: null,
    totalAmount: 150000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 0,
    remainingAmount: 150000,
    status: 'OPEN',
    maxInstallmentSemesters: null,
    note: null,
    voidReason: null,
    issueJournalEntryId: 'je-1',
    createdBy: 'u-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    items: [],
    adjustments: [],
  }
}

describe('billsService.listAllForRecap', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('paginates with limit 100 until all bills are fetched and marks truncated false', async () => {
    const page1 = Array.from({ length: 100 }, (_, i) => makeBill(i + 1))
    const page2 = Array.from({ length: 35 }, (_, i) => makeBill(i + 101))

    vi.mocked(billsApi.list)
      .mockResolvedValueOnce({
        data: page1,
        meta: { page: 1, limit: 100, total: 135 },
      })
      .mockResolvedValueOnce({
        data: page2,
        meta: { page: 2, limit: 100, total: 135 },
      })

    const result = await billsService.listAllForRecap({
      academicYearId: 'ay-1',
      fundId: 'fund-spp',
    })

    expect(billsApi.list).toHaveBeenCalledTimes(2)
    expect(billsApi.list).toHaveBeenNthCalledWith(1, {
      academicYearId: 'ay-1',
      fundId: 'fund-spp',
      page: 1,
      limit: 100,
    })
    expect(billsApi.list).toHaveBeenNthCalledWith(2, {
      academicYearId: 'ay-1',
      fundId: 'fund-spp',
      page: 2,
      limit: 100,
    })
    expect(result.data).toHaveLength(135)
    expect(result.total).toBe(135)
    expect(result.truncated).toBe(false)
  })

  it('caps fetching at MAX_BILL_RECAP_PAGES (10 pages / 1000 rows) and sets truncated true when total exceeds collected', async () => {
    vi.mocked(billsApi.list).mockImplementation((query) => {
      const page = query?.page ?? 1
      const offset = (page - 1) * 100
      return Promise.resolve({
        data: Array.from({ length: 100 }, (_, i) => makeBill(offset + i + 1)),
        meta: { page, limit: 100, total: 1250 },
      })
    })

    const result = await billsService.listAllForRecap({
      academicYearId: 'ay-1',
    })

    expect(MAX_BILL_RECAP_PAGES).toBe(10)
    expect(billsApi.list).toHaveBeenCalledTimes(10)
    expect(result.data).toHaveLength(1000)
    expect(result.total).toBe(1250)
    expect(result.truncated).toBe(true)
  })
})
