import { afterEach, describe, expect, it, vi } from 'vitest'
import {
  clearSession,
  setAccessToken,
} from '@mts241alikhlash/web-shared/utils/auth-session'
import { uploadFormData } from '@/shared/api/clients'
import { KioskHttpError, kioskRequest } from '@/shared/api/kioskClient'
import {
  extractIncompleteRecords,
  extractUnconfiguredEmployees,
} from '@/shared/api/errorMessage'
import { defaultPreviousPeriod } from '@/shared/period'
import { serializeCsv } from '@/shared/download'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/request-error'

afterEach(() => {
  vi.restoreAllMocks()
  clearSession()
})

describe('shared utilities and API helpers', () => {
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

  it('rolls January previous period back to December of prior year', () => {
    expect(defaultPreviousPeriod(new Date('2026-01-15T00:00:00Z'))).toEqual({
      year: 2025,
      month: 12,
    })
    expect(defaultPreviousPeriod(new Date('2026-04-15T00:00:00Z'))).toEqual({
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
