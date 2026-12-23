import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  academicClient,
  admissionClient,
  identityClient,
} from '@/shared/api/clients'
import {
  getAcademicYears,
  getFileBlob,
  getFormOptions,
  getGrades,
  getProvinces,
  getRegionChildren,
} from './referenceApi'

describe('referenceApi', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('calls academicClient GET /academic-years and returns every row', async () => {
    const spy = vi.spyOn(academicClient, 'GET').mockResolvedValue({
      data: {
        data: [
          {
            id: 'ay-1',
            name: '2026/2027',
            startYear: 2026,
            isActive: true,
          },
        ],
        meta: { total: 1, page: 1, limit: 100 },
      },
      response: new Response(null, { status: 200 }),
    })

    const years = await getAcademicYears()
    expect(spy).toHaveBeenCalledWith('/academic-years', {
      params: { query: { page: 1, limit: 100 } },
    })
    expect(years).toHaveLength(1)
    expect(years[0]?.name).toBe('2026/2027')
  })

  it('returns empty array gracefully on 403 or outage when fetching academic years', async () => {
    vi.spyOn(academicClient, 'GET').mockResolvedValueOnce({
      error: { message: 'Forbidden' },
      response: new Response(null, { status: 403 }),
    })
    await expect(getAcademicYears()).resolves.toEqual([])

    vi.spyOn(academicClient, 'GET').mockRejectedValueOnce(
      new ServiceRequestError(503, { message: 'Service Unavailable' }),
    )
    await expect(getAcademicYears()).resolves.toEqual([])

    vi.spyOn(academicClient, 'GET').mockRejectedValueOnce(
      new ServiceRequestError(0, { message: 'Network Error' }, 'ERR_NETWORK'),
    )
    await expect(getAcademicYears()).resolves.toEqual([])
  })

  it('fetches provinces and region children through identityClient', async () => {
    const spy = vi
      .spyOn(identityClient, 'GET')
      .mockResolvedValueOnce({
        data: {
          data: [
            {
              code: '32',
              name: 'JAWA BARAT',
              level: 'PROVINCE',
              parentCode: null,
            },
          ],
          message: 'ok',
          statusCode: 200,
        },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: {
          data: [
            {
              code: '3204',
              name: 'KAB. BANDUNG',
              level: 'REGENCY',
              parentCode: '32',
            },
          ],
          message: 'ok',
          statusCode: 200,
        },
        response: new Response(null, { status: 200 }),
      })

    const provinces = await getProvinces()
    expect(spy).toHaveBeenNthCalledWith(1, '/regions/provinces')
    expect(provinces[0]?.code).toBe('32')

    const children = await getRegionChildren('32')
    expect(spy).toHaveBeenNthCalledWith(2, '/regions/{code}/children', {
      params: { path: { code: '32' } },
    })
    expect(children[0]?.code).toBe('3204')
  })

  it('fetches form options, grades, and file blobs via admissionClient', async () => {
    const blob = new Blob(['pdf-bytes'], { type: 'application/pdf' })
    const spy = vi
      .spyOn(admissionClient, 'GET')
      .mockResolvedValueOnce({
        data: { data: { religions: [{ id: 'r1', name: 'Islam' }] } },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: [{ id: 'g7', level: 7, name: 'Kelas 7' }] },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: blob,
        response: new Response(null, { status: 200 }),
      })

    const opts = await getFormOptions()
    expect(opts.religions[0]?.name).toBe('Islam')

    const grades = await getGrades()
    expect(grades[0]?.id).toBe('g7')

    const loaded = await getFileBlob('file-1', true)
    expect(loaded).toBe(blob)
    expect(spy).toHaveBeenLastCalledWith('/admissions/files/{fileId}', {
      params: { path: { fileId: 'file-1' }, query: { download: '1' } },
      parseAs: 'blob',
    })
  })
})
