import { beforeEach, describe, expect, it, vi } from 'vitest'

const mocks = vi.hoisted(() => ({
  financeGet: vi.fn(),
  identityGet: vi.fn(),
  unwrapSpy: vi.fn(async (p: Promise<{ data?: { data?: unknown } }>) => {
    const res = await p
    return res.data?.data
  }),
  unwrapBlobSpy: vi.fn(async (p: Promise<{ data?: Blob }>) => {
    const res = await p
    if (!res.data) throw new Error('missing blob')
    return res.data
  }),
}))

vi.mock('@mts241alikhlash/web-shared/utils/service-client', () => ({
  unwrap: mocks.unwrapSpy,
  unwrapBlob: mocks.unwrapBlobSpy,
}))

vi.mock('@/shared/api/clients', () => ({
  financeClient: {
    GET: mocks.financeGet,
  },
  identityClient: {
    GET: mocks.identityGet,
  },
}))

import { reportsApi } from './reportsApi'

describe('reportsApi', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('calls unwrapBlob on /finance-reports/{reportType}/export with format=xlsx', async () => {
    const blob = new Blob(['xlsx-bytes'], {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    })
    mocks.financeGet.mockResolvedValue({
      data: blob,
      response: new Response(blob, { status: 200 }),
    })

    const result = await reportsApi.exportReport('cashbook', {
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      cashAccountId: 'ca-1',
    })

    expect(mocks.financeGet).toHaveBeenCalledWith(
      '/finance-reports/{reportType}/export',
      {
        params: {
          path: { reportType: 'cashbook' },
          query: {
            format: 'xlsx',
            fromDate: '2026-12-01',
            toDate: '2026-12-31',
            cashAccountId: 'ca-1',
          },
        },
        parseAs: 'blob',
      },
    )
    expect(mocks.unwrapBlobSpy).toHaveBeenCalledTimes(1)
    expect(result).toBe(blob)
  })

  it('fetches school unit letterhead from identity contract without extra permission parameters', async () => {
    const letterhead = {
      name: 'MTs Persis 241 Al-Ikhlash',
      address: 'Jl. Raya Garut No. 1',
      npsn: '20277777',
      nsm: '121232050001',
    }
    mocks.identityGet.mockResolvedValue({
      data: { data: letterhead },
      response: new Response(null, { status: 200 }),
    })

    const result = await reportsApi.getLetterhead()

    expect(mocks.identityGet).toHaveBeenCalledWith('/school-units/letterhead')
    expect(mocks.unwrapSpy).toHaveBeenCalledTimes(1)
    expect(result).toEqual(letterhead)
  })

  it('fetches academic years and semesters from /finance-references endpoints', async () => {
    const years = [{ id: 'ay-1', name: '2026/2027' }]
    const semesters = [
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        academicYearName: '2026/2027',
        sequence: 1,
        typeId: 'type-1',
        typeName: 'Ganjil',
        startDate: '2026-07-13',
        endDate: '2026-12-19',
        isActive: true,
      },
    ]
    mocks.financeGet
      .mockResolvedValueOnce({
        data: { data: years },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: semesters },
        response: new Response(null, { status: 200 }),
      })

    const yearsResult = await reportsApi.listAcademicYears()
    const semestersResult = await reportsApi.listSemesters()

    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      1,
      '/finance-references/academic-years',
    )
    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      2,
      '/finance-references/semesters',
    )
    expect(yearsResult).toEqual(years)
    expect(semestersResult).toEqual(semesters)
  })

  it('fetches Stage 2 arrears, student bills, savings recap, and savings card reports and exports xlsx via unwrapBlob', async () => {
    mocks.financeGet
      .mockResolvedValueOnce({
        data: { data: { asOfDate: '2026-12-31', items: [], totals: {} } },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: { asOfDate: '2026-12-31', bills: [] } },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: { asOfDate: '2026-12-31', items: [], totals: {} } },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: { userId: 'u-1', transactions: [] } },
        response: new Response(null, { status: 200 }),
      })

    await reportsApi.getArrears({ payerKind: 'STUDENT', fundId: 'fund-1' })
    await reportsApi.getStudentBills('u-1', { academicYearId: 'ay-1' })
    await reportsApi.getSavingsRecap({ asOfDate: '2026-12-31', isActive: true })
    await reportsApi.getSavingsCard('u-1', { asOfDate: '2026-12-31' })

    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      1,
      '/finance-reports/arrears',
      { params: { query: { payerKind: 'STUDENT', fundId: 'fund-1' } } },
    )
    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      2,
      '/finance-reports/student-bills/{userId}',
      {
        params: {
          path: { userId: 'u-1' },
          query: { academicYearId: 'ay-1' },
        },
      },
    )
    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      3,
      '/finance-reports/savings-recap',
      { params: { query: { asOfDate: '2026-12-31', isActive: true } } },
    )
    expect(mocks.financeGet).toHaveBeenNthCalledWith(
      4,
      '/finance-reports/savings-card/{userId}',
      {
        params: {
          path: { userId: 'u-1' },
          query: { asOfDate: '2026-12-31' },
        },
      },
    )

    const arrearsBlob = new Blob(['arrears-xlsx'])
    const savingsBlob = new Blob(['savings-xlsx'])
    mocks.financeGet
      .mockResolvedValueOnce({
        data: arrearsBlob,
        response: new Response(arrearsBlob, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: savingsBlob,
        response: new Response(savingsBlob, { status: 200 }),
      })

    const arrearsExport = await reportsApi.exportReport('arrears', {
      payerKind: 'STUDENT',
    })
    const savingsExport = await reportsApi.exportReport('savings-recap', {
      asOfDate: '2026-12-31',
    })

    expect(arrearsExport).toBe(arrearsBlob)
    expect(savingsExport).toBe(savingsBlob)
    expect(mocks.unwrapBlobSpy).toHaveBeenCalledTimes(2)
  })
})
