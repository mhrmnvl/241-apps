import { beforeEach, describe, expect, it, vi } from 'vitest'
import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import {
  addStaffPayment,
  cancelQueuePayment,
  getPaymentQueue,
  verifyQueuePayment,
} from './paymentQueueApi'

interface CapturedMultipartInit {
  body: Record<string, string>
  bodySerializer: (body: Record<string, string>) => FormData
}

const mocks = vi.hoisted(() => ({
  get: vi.fn(),
  post: vi.fn(),
  patch: vi.fn(),
}))

vi.mock('@/shared/api/clients', () => ({
  unwrap,
  unwrapPage,
  admissionClient: {
    GET: mocks.get,
    POST: mocks.post,
    PATCH: mocks.patch,
  },
}))

describe('paymentQueueApi', () => {
  beforeEach(() => {
    mocks.get.mockReset()
    mocks.post.mockReset()
    mocks.patch.mockReset()
  })

  it('unwraps typed QueueResponse with meta.counts.{pending,verified,rejected}', async () => {
    mocks.get.mockResolvedValue({
      data: {
        data: [],
        meta: {
          counts: { pending: 3, verified: 7, rejected: 1 },
          total: 3,
          page: 1,
          limit: 10,
          totalPages: 1,
        },
        message: 'ok',
        statusCode: 200,
      },
      response: new Response(null, { status: 200 }),
    })

    const page = await getPaymentQueue({
      status: 'PENDING',
      page: 1,
      limit: 10,
    })
    expect(page.meta.counts).toEqual({ pending: 3, verified: 7, rejected: 1 })
    expect(page.meta.total).toBe(3)
  })

  it('serializes multipart FormData with required transferDate on addStaffPayment', async () => {
    let capturedInit: CapturedMultipartInit | undefined
    mocks.post.mockImplementation(
      (_path: string, init: CapturedMultipartInit) => {
        capturedInit = init
        return Promise.resolve({
          data: {
            data: { applicationId: 'app-1', status: 'VERIFIED' },
            message: 'ok',
            statusCode: 201,
          },
          response: new Response(null, { status: 201 }),
        })
      },
    )

    const file = new File(['img'], 'bukti.jpg', { type: 'image/jpeg' })
    await addStaffPayment(
      {
        applicationId: 'app-1',
        bankAccountId: 'ba-1',
        bankName: 'BSI',
        senderAccountName: 'Ahmad',
        transferDate: '2026-05-10',
      },
      file,
    )

    const serialized = capturedInit?.bodySerializer({})
    expect(serialized).toBeInstanceOf(FormData)
    if (serialized instanceof FormData) {
      expect(serialized.get('applicationId')).toBe('app-1')
      expect(serialized.get('bankAccountId')).toBe('ba-1')
      expect(serialized.get('transferDate')).toBe('2026-05-10')
      expect(serialized.get('file')).toBe(file)
    }
  })

  it('calls verify and cancel endpoints with expected payloads', async () => {
    mocks.patch.mockResolvedValue({
      data: { data: { applicationId: 'app-1', status: 'VERIFIED' } },
      response: new Response(null, { status: 200 }),
    })
    mocks.post.mockResolvedValue({
      data: { data: { applicationId: 'app-1', status: 'REJECTED' } },
      response: new Response(null, { status: 201 }),
    })

    await verifyQueuePayment('app-1', 'VERIFIED')
    await cancelQueuePayment('app-1', 'Salah nominal')
    expect(mocks.patch).toHaveBeenCalledWith(
      '/admissions/payments/{applicationId}/verify',
      {
        params: { path: { applicationId: 'app-1' } },
        body: { status: 'VERIFIED', note: null },
      },
    )
    expect(mocks.post).toHaveBeenCalledWith(
      '/admissions/payments/{applicationId}/cancel',
      {
        params: { path: { applicationId: 'app-1' } },
        body: { note: 'Salah nominal' },
      },
    )
  })
})
