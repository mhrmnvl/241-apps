// @vitest-environment happy-dom
import { defineComponent, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { counselingClient } from '@/shared/api/clients'
import { useCounselingAttachment } from '@/shared/api/useCounselingAttachment'

describe('useCounselingAttachment', () => {
  let serial = 0
  let createObjectURLSpy: ReturnType<typeof vi.spyOn>
  let revokeObjectURLSpy: ReturnType<typeof vi.spyOn>

  beforeEach(() => {
    serial = 0
    vi.restoreAllMocks()
    createObjectURLSpy = vi
      .spyOn(URL, 'createObjectURL')
      .mockImplementation(() => {
        serial += 1
        return `blob:mock-${serial}`
      })
    revokeObjectURLSpy = vi
      .spyOn(URL, 'revokeObjectURL')
      .mockImplementation(() => undefined)
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  function mountAssetConsumer(initialId: string | null | undefined) {
    const attachmentId = ref<string | null | undefined>(initialId)
    let state!: ReturnType<typeof useCounselingAttachment>

    const Harness = defineComponent({
      setup() {
        state = useCounselingAttachment(attachmentId)
        return () => null
      },
    })

    const wrapper = mount(Harness)
    return { attachmentId, state, wrapper }
  }

  it('fetches attachment blob, creates object URL, and revokes on change and unmount', async () => {
    const getSpy = vi.spyOn(counselingClient, 'GET').mockImplementation(() =>
      Promise.resolve({
        data: new Blob(['file-bytes'], { type: 'image/png' }),
        response: new Response(null, { status: 200 }),
      }),
    )

    const { attachmentId, state, wrapper } = mountAssetConsumer('att-1')
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith(
      '/counseling-attachments/{id}/content',
      {
        params: { path: { id: 'att-1' } },
        parseAs: 'blob',
      },
    )
    expect(createObjectURLSpy).toHaveBeenCalledTimes(1)
    expect(state.url.value).toBe('blob:mock-1')
    expect(state.loading.value).toBe(false)
    expect(state.error.value).toBeNull()

    attachmentId.value = 'att-2'
    await flushPromises()

    expect(revokeObjectURLSpy).toHaveBeenCalledWith('blob:mock-1')
    expect(state.url.value).toBe('blob:mock-2')

    attachmentId.value = null
    await flushPromises()

    expect(revokeObjectURLSpy).toHaveBeenCalledWith('blob:mock-2')
    expect(state.url.value).toBeNull()
    expect(getSpy).toHaveBeenCalledTimes(2)

    attachmentId.value = 'att-3'
    await flushPromises()
    expect(state.url.value).toBe('blob:mock-3')

    wrapper.unmount()

    expect(revokeObjectURLSpy).toHaveBeenCalledWith('blob:mock-3')
    expect(state.url.value).toBeNull()
  })

  it('exposes Indonesian error when attachment request fails', async () => {
    vi.spyOn(counselingClient, 'GET').mockResolvedValueOnce({
      error: { message: 'Forbidden' },
      response: new Response(null, { status: 403 }),
    })

    const { state, wrapper } = mountAssetConsumer('att-forbidden')
    await flushPromises()

    expect(state.url.value).toBeNull()
    expect(state.loading.value).toBe(false)
    expect(state.error.value).toContain('izin')

    wrapper.unmount()
  })
})
