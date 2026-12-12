// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import * as referenceApi from '../api/referenceApi'
import FilePreviewDialog from './FilePreviewDialog.vue'

const passthrough = { template: '<div><slot /></div>' }

const stubs = {
  Dialog: {
    props: ['open'],
    emits: ['update:open'],
    template: '<div v-if="open"><slot /></div>',
  },
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogFooter: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
}

describe('FilePreviewDialog', () => {
  const createUrl = vi.fn(() => 'blob:mock-preview-url')
  const revokeUrl = vi.fn()

  beforeEach(() => {
    vi.restoreAllMocks()
    createUrl.mockClear()
    revokeUrl.mockClear()
    vi.stubGlobal('URL', {
      ...URL,
      createObjectURL: createUrl,
      revokeObjectURL: revokeUrl,
    })
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('loads image blob preview and revokes object URL when closed', async () => {
    const blob = new Blob(['img'], { type: 'image/webp' })
    const getSpy = vi.spyOn(referenceApi, 'getFileBlob').mockResolvedValue(blob)

    const wrapper = mount(FilePreviewDialog, {
      props: {
        open: true,
        file: { id: 'f-1', originalName: 'foto.webp', mimeType: 'image/webp' },
      },
      global: { stubs },
    })
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith('f-1')
    expect(createUrl).toHaveBeenCalledWith(blob)
    expect(wrapper.get('img').attributes('src')).toBe('blob:mock-preview-url')

    await wrapper.setProps({ open: false })
    await flushPromises()
    expect(revokeUrl).toHaveBeenCalledWith('blob:mock-preview-url')
    wrapper.unmount()
  })

  it('renders PDF in iframe and revokes object URL on unmount', async () => {
    const blob = new Blob(['pdf'], { type: 'application/pdf' })
    vi.spyOn(referenceApi, 'getFileBlob').mockResolvedValue(blob)

    const wrapper = mount(FilePreviewDialog, {
      props: {
        open: true,
        file: {
          id: 'f-2',
          originalName: 'kk.pdf',
          mimeType: 'application/pdf',
        },
      },
      global: { stubs },
    })
    await flushPromises()

    expect(wrapper.get('iframe').attributes('src')).toBe(
      'blob:mock-preview-url',
    )
    wrapper.unmount()
    expect(revokeUrl).toHaveBeenCalledWith('blob:mock-preview-url')
  })

  it('shows error state with retry and supports non-previewable fallback', async () => {
    const getSpy = vi
      .spyOn(referenceApi, 'getFileBlob')
      .mockRejectedValueOnce(new Error('gagal'))
      .mockResolvedValueOnce(new Blob(['ok'], { type: 'image/png' }))

    const wrapper = mount(FilePreviewDialog, {
      props: {
        open: true,
        file: { id: 'f-3', originalName: 'bukti.png', mimeType: 'image/png' },
      },
      global: { stubs },
    })
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    const retry = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Coba lagi'))
    await retry?.trigger('click')
    await flushPromises()
    expect(getSpy).toHaveBeenCalledTimes(2)
    expect(wrapper.find('img').exists()).toBe(true)

    await wrapper.setProps({
      file: {
        id: 'f-4',
        originalName: 'arsip.zip',
        mimeType: 'application/zip',
      },
    })
    await flushPromises()
    expect(wrapper.text()).toContain('Pratinjau tidak tersedia')
    wrapper.unmount()
  })
})
