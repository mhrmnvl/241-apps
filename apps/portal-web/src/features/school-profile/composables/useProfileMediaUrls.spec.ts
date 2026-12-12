// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import { useProfileMediaUrls } from './useProfileMediaUrls'

describe('useProfileMediaUrls', () => {
  const createObjectURL = vi.fn(() => 'blob:mock-1')
  const revokeObjectURL = vi.fn()

  beforeEach(() => {
    vi.restoreAllMocks()
    createObjectURL.mockClear()
    revokeObjectURL.mockClear()
    vi.stubGlobal('URL', {
      ...URL,
      createObjectURL,
      revokeObjectURL,
    })
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('fetches authenticated blobs, deduplicates concurrent calls, remembers uploads, and revokes on unmount', async () => {
    const fetchSpy = vi
      .spyOn(schoolProfileAdminApi, 'fetchMediaBlob')
      .mockResolvedValue(new Blob(['img'], { type: 'image/webp' }))

    let apiRef: ReturnType<typeof useProfileMediaUrls> | null = null
    const Host = defineComponent({
      setup() {
        apiRef = useProfileMediaUrls()
        return () => null
      },
    })

    const wrapper = mount(Host)
    expect(apiRef).not.toBeNull()
    if (!apiRef) return
    const composable: ReturnType<typeof useProfileMediaUrls> = apiRef

    await Promise.all([
      composable.ensureMediaUrl('file-1'),
      composable.ensureMediaUrl('file-1'),
    ])
    await flushPromises()

    expect(fetchSpy).toHaveBeenCalledTimes(1)
    expect(fetchSpy).toHaveBeenCalledWith('file-1')
    expect(composable.resolveUrl('file-1')).toBe('blob:mock-1')

    composable.rememberUploadedUrl('file-2', 'https://signed.example/file-2')
    expect(composable.resolveUrl('file-2')).toBe(
      'https://signed.example/file-2',
    )
    expect(composable.resolveUrl(null, '/hero/baiat.webp')).toBe(
      '/hero/baiat.webp',
    )

    wrapper.unmount()
    expect(revokeObjectURL).toHaveBeenCalledWith('blob:mock-1')
  })

  it('does not create or leak a blob URL when unmounted while fetchMediaBlob is in-flight', async () => {
    let resolveBlob!: (blob: Blob) => void
    vi.spyOn(schoolProfileAdminApi, 'fetchMediaBlob').mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveBlob = resolve
        }),
    )

    let apiRef: ReturnType<typeof useProfileMediaUrls> | null = null
    const Host = defineComponent({
      setup() {
        apiRef = useProfileMediaUrls()
        return () => null
      },
    })

    const wrapper = mount(Host)
    expect(apiRef).not.toBeNull()
    if (!apiRef) return
    const composable: ReturnType<typeof useProfileMediaUrls> = apiRef

    const inflight = composable.ensureMediaUrl('file-inflight')
    wrapper.unmount()
    resolveBlob(new Blob(['img'], { type: 'image/webp' }))
    await inflight
    await flushPromises()

    expect(createObjectURL).not.toHaveBeenCalled()
  })
})
