// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { makeTestUser } from '@/__tests__/fixtures'
import { mediaApi } from '../api/mediaApi'
import {
  resetDraftMediaPreviewsForTest,
  useDraftMediaPreviews,
} from './useDraftMediaPreviews'

vi.mock('../api/mediaApi', () => ({
  mediaApi: {
    listLibrary: vi.fn(),
    upload: vi.fn(),
  },
}))

function mountHarness(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.setUser(makeTestUser(permissions))
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  let exposed!: ReturnType<typeof useDraftMediaPreviews>
  const Harness = defineComponent({
    setup() {
      exposed = useDraftMediaPreviews()
      return () => null
    },
  })
  const wrapper = mount(Harness, {
    global: { plugins: [pinia, [VueQueryPlugin, { queryClient }]] },
  })
  return { wrapper, exposed }
}

describe('useDraftMediaPreviews', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    resetDraftMediaPreviewsForTest()
  })

  it('skips GET /portal/media when user lacks portal-posts.read and resolves local uploads first', async () => {
    const { exposed, wrapper } = mountHarness(['portal-albums.update'])
    await nextTick()

    expect(mediaApi.listLibrary).not.toHaveBeenCalled()
    expect(exposed.resolveMediaPreview('file-1')).toBe(
      '/portal/public/media/file-1',
    )

    exposed.rememberPreview('file-1', 'https://s3.local/presigned-1')
    expect(exposed.resolveMediaPreview('file-1')).toBe(
      'https://s3.local/presigned-1',
    )
    expect(
      exposed.resolveMediaPreview(
        '/portal/public/media/file-1?variant=preview',
      ),
    ).toBe('https://s3.local/presigned-1')

    wrapper.unmount()
  })

  it('fetches GET /portal/media when user has portal-posts.read and prefers remembered uploads over library URL', async () => {
    vi.mocked(mediaApi.listLibrary).mockResolvedValue([
      {
        id: '123e4567-e89b-12d3-a456-426614174000',
        filename: 'a.webp',
        originalName: 'a.webp',
        mimeType: 'image/webp',
        sizeBytes: 1200,
        createdAt: '2026-12-12T00:00:00Z',
        previewUrl: 'https://s3.local/library-url',
        publicUrl: '/portal/public/media/123e4567-e89b-12d3-a456-426614174000',
      },
    ])

    const { exposed, wrapper } = mountHarness(['portal-posts.read'])
    await vi.waitFor(() => {
      expect(mediaApi.listLibrary).toHaveBeenCalledTimes(1)
      expect(
        exposed.resolveMediaPreview('123e4567-e89b-12d3-a456-426614174000'),
      ).toBe('https://s3.local/library-url')
    })

    exposed.rememberPreview(
      '123e4567-e89b-12d3-a456-426614174000',
      'https://s3.local/fresh-upload',
    )
    expect(
      exposed.resolveMediaPreview(
        '/portal/public/media/123e4567-e89b-12d3-a456-426614174000',
      ),
    ).toBe('https://s3.local/fresh-upload')

    wrapper.unmount()
  })
})
