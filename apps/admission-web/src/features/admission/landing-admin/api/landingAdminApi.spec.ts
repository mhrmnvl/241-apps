import { beforeEach, describe, expect, it, vi } from 'vitest'
import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { LANDING_DEFAULTS } from '@/test/landingDefaults'
import {
  discardLandingDraft,
  getLandingDraft,
  publishLanding,
  updateLandingSection,
  uploadLandingImage,
} from './landingAdminApi'

interface CapturedPutInit {
  params: { path: { key: string } }
  body: { content: Record<string, never> }
  bodySerializer: (body: { content: Record<string, never> }) => string
}

interface CapturedUploadInit {
  body: { file: string; purpose: string }
  bodySerializer: (body: { file: string; purpose: string }) => FormData
}

const mocks = vi.hoisted(() => ({
  get: vi.fn(),
  put: vi.fn(),
  post: vi.fn(),
}))

vi.mock('@/shared/api/clients', () => ({
  unwrap,
  admissionClient: {
    GET: mocks.get,
    PUT: mocks.put,
    POST: mocks.post,
  },
}))

describe('landingAdminApi', () => {
  beforeEach(() => {
    mocks.get.mockReset()
    mocks.put.mockReset()
    mocks.post.mockReset()
  })

  it('decodes landing draft overview sections cleanly via parseLandingPublished', async () => {
    mocks.get.mockResolvedValue({
      data: {
        data: {
          sections: {
            hero: { ...LANDING_DEFAULTS.hero, eyebrow: 'Custom Draft' },
            life: null,
            info: null,
            steps: null,
            faq: null,
            stories: null,
            closing: null,
          },
          defaults: LANDING_DEFAULTS,
          hasUnpublishedChanges: true,
          publishedAt: '2026-10-01T00:00:00Z',
        },
        message: 'ok',
        statusCode: 200,
      },
      response: new Response(null, { status: 200 }),
    })

    const overview = await getLandingDraft()
    expect(overview.hasUnpublishedChanges).toBe(true)
    expect(overview.sections.hero?.eyebrow).toBe('Custom Draft')
    expect(overview.sections.life).toEqual(LANDING_DEFAULTS.life)
    expect(overview.defaults.hero).toEqual(LANDING_DEFAULTS.hero)
  })

  it('serializes dynamic section content via bodySerializer without casts', async () => {
    let capturedPath = ''
    let capturedInit: CapturedPutInit | undefined
    mocks.put.mockImplementation((path: string, init: CapturedPutInit) => {
      capturedPath = path
      capturedInit = init
      return Promise.resolve({
        data: {
          data: {
            sections: {
              hero: null,
              life: null,
              info: null,
              steps: null,
              faq: null,
              stories: null,
              closing: null,
            },
            hasUnpublishedChanges: true,
            publishedAt: null,
          },
          message: 'ok',
          statusCode: 200,
        },
        response: new Response(null, { status: 200 }),
      })
    })

    await updateLandingSection('closing', LANDING_DEFAULTS.closing)
    expect(mocks.put).toHaveBeenCalledTimes(1)
    expect(capturedPath).toBe('/admissions/landing/sections/{key}')
    expect(capturedInit?.params.path.key).toBe('closing')
    expect(capturedInit?.body).toEqual({ content: {} })
    const serialized = capturedInit?.bodySerializer({ content: {} })
    expect(serialized).toBe(
      JSON.stringify({ content: LANDING_DEFAULTS.closing }),
    )
  })

  it('uploads landing images using multipart FormData with purpose poster or photo', async () => {
    let capturedPath = ''
    let capturedInit: CapturedUploadInit | undefined
    mocks.post.mockImplementation((path: string, init: CapturedUploadInit) => {
      capturedPath = path
      capturedInit = init
      return Promise.resolve({
        data: {
          data: { id: 'img-1', width: 1080, height: 1920, sizeBytes: 51200 },
          message: 'ok',
          statusCode: 201,
        },
        response: new Response(null, { status: 201 }),
      })
    })

    const file = new File(['abc'], 'poster.webp', { type: 'image/webp' })
    const uploaded = await uploadLandingImage(file, 'poster')
    expect(uploaded.id).toBe('img-1')
    expect(capturedPath).toBe('/admissions/landing/images')
    const serialized = capturedInit?.bodySerializer({
      file: file.name,
      purpose: 'poster',
    })
    expect(serialized).toBeInstanceOf(FormData)
    if (serialized instanceof FormData) {
      expect(serialized.get('purpose')).toBe('poster')
      expect(serialized.get('file')).toBe(file)
    }
  })

  it('calls publish and discard endpoints cleanly', async () => {
    mocks.post
      .mockResolvedValueOnce({
        data: {
          data: { publishedAt: '2026-10-10T00:00:00Z' },
          message: 'ok',
          statusCode: 200,
        },
        response: new Response(null, { status: 200 }),
      })
      .mockResolvedValueOnce({
        data: { data: { discarded: true }, message: 'ok', statusCode: 200 },
        response: new Response(null, { status: 200 }),
      })

    await publishLanding()
    await discardLandingDraft()
    expect(mocks.post).toHaveBeenNthCalledWith(1, '/admissions/landing/publish')
    expect(mocks.post).toHaveBeenNthCalledWith(2, '/admissions/landing/discard')
  })
})
