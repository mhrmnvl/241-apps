// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { makeTestUser } from '@/test/fixtures'
import { mediaApi } from '../api/mediaApi'
import { resetDraftMediaPreviewsForTest } from '../composables/useDraftMediaPreviews'
import MediaLibraryDialog from './MediaLibraryDialog.vue'

vi.mock('../api/mediaApi', () => ({
  mediaApi: {
    listLibrary: vi.fn(),
    upload: vi.fn(),
  },
}))

const { compressImage } = vi.hoisted(() => ({
  compressImage: vi.fn<(file: File) => Promise<File | null>>(),
}))
vi.mock('@mts241alikhlash/web-shared/utils/compress-image', () => ({
  compressImage,
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

const DialogStub = {
  props: ['open'],
  template: '<div v-if="open"><slot /></div>',
}

function mountDialog(
  permissions: string[],
  props: {
    open?: boolean
    withCaption?: boolean
    requireAltText?: boolean
    allowPdf?: boolean
  } = {},
) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.setUser(makeTestUser(permissions))
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(MediaLibraryDialog, {
    props: { open: true, ...props },
    global: {
      plugins: [pinia, [VueQueryPlugin, { queryClient }]],
      stubs: {
        Dialog: DialogStub,
        DialogContent: { template: '<div><slot /></div>' },
        DialogHeader: { template: '<div><slot /></div>' },
        DialogTitle: { template: '<h2><slot /></h2>' },
        DialogDescription: { template: '<p><slot /></p>' },
        DialogBody: { template: '<div><slot /></div>' },
        DialogFooter: { template: '<div><slot /></div>' },
      },
    },
  })
}

describe('MediaLibraryDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    resetDraftMediaPreviewsForTest()
  })

  it('skips library fetch when lacking portal-posts.read and still uploads with files.create', async () => {
    vi.mocked(mediaApi.upload).mockResolvedValue({
      id: 'new-file-id',
      filename: 'foto.webp',
      originalName: 'foto.webp',
      mimeType: 'image/webp',
      sizeBytes: 2048,
      storageKey: 'portal/new-file-id.webp',
      url: 'https://s3.local/new-file-id',
      createdAt: '2026-12-12T00:00:00Z',
    })

    const wrapper = mountDialog(['files.create'])
    await flushPromises()

    expect(mediaApi.listLibrary).not.toHaveBeenCalled()

    const fileInput = wrapper.find('input[type="file"]')
    const file = new File([new Uint8Array(6 * 1024 * 1024)], 'foto.webp', {
      type: 'image/webp',
    })
    const smaller = new File(['abc'], 'foto.webp', { type: 'image/webp' })
    compressImage.mockResolvedValueOnce(smaller)
    Object.defineProperty(fileInput.element, 'files', {
      value: [file],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    expect(mediaApi.upload).toHaveBeenCalledWith(smaller)

    const confirmBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Gunakan gambar'))
    expect(confirmBtn?.attributes('disabled')).toBeDefined()

    const altInput = wrapper.find('#media-alt')
    await altInput.setValue('Upacara bendera')
    await confirmBtn?.trigger('click')

    const emitted = wrapper.emitted('select')
    expect(emitted).toHaveLength(1)
    expect(emitted?.[0]?.[0]).toEqual({
      fileId: 'new-file-id',
      originalName: 'foto.webp',
      mimeType: 'image/webp',
      publicUrl: '/portal/public/media/new-file-id',
      previewUrl: 'https://s3.local/new-file-id',
      altText: 'Upacara bendera',
    })
  })

  it('rejects files over 5 MB before calling mediaApi.upload', async () => {
    vi.mocked(mediaApi.listLibrary).mockResolvedValue([])
    const wrapper = mountDialog(['portal-posts.read', 'files.create'])
    await flushPromises()

    const oversized = new File(
      [new Uint8Array(5 * 1024 * 1024 + 1)],
      'big.png',
      {
        type: 'image/png',
      },
    )
    const fileInput = wrapper.find('input[type="file"]')
    Object.defineProperty(fileInput.element, 'files', {
      value: [oversized],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    expect(mediaApi.upload).not.toHaveBeenCalled()
  })
})
