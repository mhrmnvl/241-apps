import { afterEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import {
  clearSession,
  setAccessToken,
} from '@mts241alikhlash/web-shared/utils/auth-session'
import { uploadFormData } from '@/shared/api/clients'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
import { KioskHttpError, kioskRequest } from '@/shared/api/kioskClient'
import {
  extractIncompleteRecords,
  extractUnconfiguredEmployees,
} from '@/shared/api/errorMessage'
import {
  extractJakartaTime,
  formatJakartaTime,
  toJakartaIso,
  todayJakartaDate,
} from '@/shared/date'
import {
  defaultPreviousPeriod,
  formatPeriod,
  formatRupiah,
} from '@/shared/money'
import { serializeCsv } from '@/shared/download'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'

vi.mock('vue-sonner', () => ({
  toast: { warning: vi.fn(), error: vi.fn(), success: vi.fn() },
}))

afterEach(() => {
  vi.restoreAllMocks()
  clearSession()
})

describe('shared utilities and API helpers', () => {
  it('fetches multiple pages up to total without truncating at 100', async () => {
    const pages = vi
      .fn()
      .mockResolvedValueOnce({
        data: Array.from({ length: 100 }, (_, i) => i + 1),
        meta: { total: 140 },
      })
      .mockResolvedValueOnce({
        data: Array.from({ length: 40 }, (_, i) => i + 101),
        meta: { total: 140 },
      })

    const rows = await fetchAllPages(pages)
    expect(rows).toHaveLength(140)
    expect(pages).toHaveBeenNthCalledWith(1, 1, 100)
    expect(pages).toHaveBeenNthCalledWith(2, 2, 100)
  })

  it('warns when total exceeds bounded page ceiling', async () => {
    const pages = vi.fn().mockResolvedValue({
      data: Array.from({ length: 100 }, (_, i) => i),
      meta: { total: 500 },
    })

    const rows = await fetchAllPages(pages, 2)
    expect(rows).toHaveLength(200)
    expect(toast.warning).toHaveBeenCalled()
  })

  it('never attaches logged-in user JWT on kioskRequest and supports explicit bearer for pair', async () => {
    setAccessToken('user-jwt-secret')
    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockImplementation(() =>
      Promise.resolve(
        new Response(JSON.stringify({ data: { anchorId: 'a1' } }), {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        }),
      ),
    )

    const clock = await kioskRequest<{ data: { anchorId: string } }>(
      '/presence/scans/clock',
    )
    expect(clock.data.anchorId).toBe('a1')
    const firstInit = fetchSpy.mock.calls[0]?.[1]
    expect(firstInit?.credentials).toBe('include')
    const firstHeaders = new Headers(firstInit?.headers)
    expect(firstHeaders.get('Authorization')).toBeNull()

    await kioskRequest('/presence/scans/pair', {
      method: 'POST',
      bearerToken: 'device-token-123',
    })
    const secondHeaders = new Headers(fetchSpy.mock.calls[1]?.[1]?.headers)
    expect(secondHeaders.get('Authorization')).toBe('Bearer device-token-123')
  })

  it('throws KioskHttpError on HTTP error status without losing status code', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ message: 'Unauthorized' }), {
        status: 401,
        headers: { 'Content-Type': 'application/json' },
      }),
    )

    await expect(
      kioskRequest('/presence/scans', { method: 'POST', body: {} }),
    ).rejects.toMatchObject({
      name: 'KioskHttpError',
      status: 401,
    })
    expect(new KioskHttpError(403, 'Forbidden').status).toBe(403)
  })

  it('formats and converts daily attendance timestamps in Asia/Jakarta (+07:00)', () => {
    expect(formatJakartaTime('2026-04-10T00:30:00.000Z')).toBe('07:30')
    expect(extractJakartaTime('2026-04-10T07:15:00.000Z')).toBe('14:15')
    expect(toJakartaIso('2026-04-10', '07:30')).toBe(
      '2026-04-10T07:30:00+07:00',
    )
    expect(todayJakartaDate(new Date('2026-04-10T18:30:00.000Z'))).toBe(
      '2026-04-11',
    )
  })

  it('formats integer Rupiah and rolls January previous period back to December of prior year', () => {
    expect(formatRupiah(3_500_000)).toMatch(/3\.500\.000/)
    expect(formatRupiah(null)).toBe('-')
    expect(formatPeriod(2026, 4)).toBe('April 2026')
    expect(defaultPreviousPeriod(new Date(2026, 0, 15))).toEqual({
      year: 2025,
      month: 12,
    })
    expect(defaultPreviousPeriod(new Date(2026, 3, 15))).toEqual({
      year: 2026,
      month: 3,
    })
  })

  it('neutralizes CSV formula prefixes and adds UTF-8 BOM', () => {
    const csv = serializeCsv([{ Nama: '=SUM(A1)', Hadir: 20 }])
    expect(csv).toBe("\uFEFFNama,Hadir\n'=SUM(A1),20")
  })

  it('builds FormData cleanly and extracts structured 422/409 error arrays', () => {
    const file = new File(['abc'], 'pegawai.xlsx')
    const uploaded = uploadFormData(file)
    expect(uploaded.body.file).toBe('pegawai.xlsx')
    expect(uploaded.bodySerializer()).toBeInstanceOf(FormData)

    const payrollErr = new ServiceRequestError(422, {
      message: 'Unconfigured',
      employees: ['Budi', 'Siti'],
    } as Record<string, unknown>)
    expect(extractUnconfiguredEmployees(payrollErr)).toEqual(['Budi', 'Siti'])

    const periodErr = new ServiceRequestError(409, {
      message: 'Incomplete',
      incomplete: [{ userId: 'u1', displayName: 'Ahmad', date: '2026-04-02' }],
    } as Record<string, unknown>)
    expect(extractIncompleteRecords(periodErr)).toHaveLength(1)
  })
})
