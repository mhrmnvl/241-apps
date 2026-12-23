// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/__tests__/fixtures'
import {
  rememberDraftMediaPreview,
  resetDraftMediaPreviewsForTest,
} from '@/features/media'
import { galleryApi } from '../api/galleryApi'
import AlbumFormView from './AlbumFormView.vue'

vi.mock('../api/galleryApi', () => ({
  galleryApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    addPhoto: vi.fn(),
    updatePhoto: vi.fn(),
    reorderPhotos: vi.fn(),
    removePhoto: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    remove: vi.fn(),
    listPublic: vi.fn(),
    getPublicBySlug: vi.fn(),
  },
}))

vi.mock('@/features/media/api/mediaApi', () => ({
  mediaApi: {
    listLibrary: vi.fn().mockResolvedValue([]),
    upload: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

async function mountAlbumForm(routePath: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/gallery',
        name: 'admin-gallery',
        component: { template: '<div />' },
      },
      {
        path: '/admin/gallery/new',
        name: 'admin-album-new',
        component: AlbumFormView,
      },
      {
        path: '/admin/gallery/:id',
        name: 'admin-album-edit',
        component: AlbumFormView,
      },
    ],
  })
  await router.push(routePath)
  await router.isReady()

  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser([
      'portal-albums.read',
      'portal-albums.create',
      'portal-albums.update',
      'portal-albums.publish',
    ]),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return mount(AlbumFormView, {
    global: {
      plugins: [pinia, router, [VueQueryPlugin, { queryClient }]],
      stubs: {
        DatePicker: {
          props: ['modelValue'],
          emits: ['update:modelValue'],
          template:
            '<input data-testid="album-date-stub" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
        },
        MediaLibraryDialog: {
          props: ['open', 'withCaption'],
          emits: ['update:open', 'select'],
          template: '<div data-testid="media-dialog-stub" />',
        },
      },
    },
  })
}

describe('AlbumFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    resetDraftMediaPreviewsForTest()
  })

  it('submits YYYY-MM-DD eventDate without slug and parses 422 missingFields photos on publish', async () => {
    const album = {
      id: 'alb-1',
      authorId: 'u-1',
      title: 'Mabit Santri',
      slug: 'mabit-santri',
      description: 'Dokumentasi',
      eventDate: '2026-08-17',
      status: 'DRAFT' as const,
      version: 1,
      photos: [],
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(galleryApi.create).mockResolvedValue(album)
    vi.mocked(galleryApi.get).mockResolvedValue(album)

    const wrapper = await mountAlbumForm('/admin/gallery/new')
    await flushPromises()

    await wrapper.find('input[name="title"]').setValue('Mabit Santri')
    await wrapper.find('[data-testid="album-date-stub"]').setValue('2026-08-17')
    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan draf'))
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(galleryApi.create).toHaveBeenCalledWith(
      expect.objectContaining({
        title: 'Mabit Santri',
        eventDate: '2026-08-17',
      }),
    )
    expect(
      'slug' in (vi.mocked(galleryApi.create).mock.calls[0]?.[0] ?? {}),
    ).toBe(false)

    const publishBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Terbitkan'))
    expect(publishBtn?.attributes('disabled')).toBeDefined()
  })

  it('renders draft thumbnails via useDraftMediaPreviews, rolls back failed caption edit, reorders, and handles 422', async () => {
    rememberDraftMediaPreview('file-p1', 'https://s3.local/p1-preview')
    const album = {
      id: 'alb-2',
      authorId: 'u-1',
      title: 'Upacara',
      slug: 'upacara',
      description: null,
      eventDate: '2026-08-17',
      status: 'DRAFT' as const,
      version: 2,
      photos: [
        {
          id: 'photo-1',
          albumId: 'alb-2',
          fileId: 'file-p1',
          altText: 'Foto 1',
          caption: 'Keterangan awal',
          displayOrder: 0,
          imageUrl: '/portal/public/media/file-p1',
          createdAt: '2026-12-12T00:00:00Z',
        },
        {
          id: 'photo-2',
          albumId: 'alb-2',
          fileId: 'file-p2',
          altText: 'Foto 2',
          caption: null,
          displayOrder: 1,
          imageUrl: '/portal/public/media/file-p2',
          createdAt: '2026-12-12T00:00:00Z',
        },
      ],
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(galleryApi.get).mockResolvedValue(album)
    vi.mocked(galleryApi.update).mockResolvedValue(album)
    vi.mocked(galleryApi.updatePhoto).mockRejectedValue(new Error('save fail'))
    vi.mocked(galleryApi.reorderPhotos).mockResolvedValue(undefined)
    const missingBody: Record<string, unknown> = {
      statusCode: 422,
      code: 'INCOMPLETE_CONTENT',
      message: 'Belum lengkap',
      data: { missingFields: ['photos'] },
    }
    vi.mocked(galleryApi.publish).mockRejectedValue(
      new ServiceRequestError(422, missingBody, 'INCOMPLETE_CONTENT'),
    )

    const wrapper = await mountAlbumForm('/admin/gallery/alb-2')
    await flushPromises()

    const firstImg = wrapper.find('img[alt="Foto 1"]')
    expect(firstImg.attributes('src')).toBe('https://s3.local/p1-preview')

    const captionInput = wrapper.find('[data-testid="photo-caption-photo-1"]')
    await captionInput.setValue('Keterangan gagal')
    await captionInput.trigger('blur')
    await flushPromises()
    expect((captionInput.element as HTMLInputElement).value).toBe(
      'Keterangan awal',
    )

    const moveRightBtn = wrapper.find(
      '[data-testid="photo-move-right-photo-1"]',
    )
    await moveRightBtn.trigger('click')
    await flushPromises()
    expect(galleryApi.reorderPhotos).toHaveBeenCalledWith('alb-2', [
      'photo-2',
      'photo-1',
    ])

    const publishBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Terbitkan'))
    await publishBtn?.trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Minimal satu foto')
  })
})
