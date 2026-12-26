// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/test/fixtures'
import {
  rememberDraftMediaPreview,
  resetDraftMediaPreviewsForTest,
} from '@/features/media'
import { postApi } from '../api/postApi'
import PostFormView from './PostFormView.vue'

vi.mock('../api/postApi', () => ({
  postApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    archive: vi.fn(),
    pin: vi.fn(),
    remove: vi.fn(),
    restore: vi.fn(),
  },
}))

vi.mock('@/features/taxonomy/api/taxonomyApi', () => ({
  taxonomyApi: {
    listCategories: vi.fn().mockResolvedValue([
      {
        id: 'cat-1',
        name: 'Prestasi',
        slug: 'prestasi',
        displayOrder: 1,
        isActive: true,
      },
    ]),
    listPublicCategories: vi.fn().mockResolvedValue([]),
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

async function mountPostForm(routePath: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/content/new/:type',
        name: 'admin-post-new',
        component: PostFormView,
      },
      {
        path: '/admin/content/:id',
        name: 'admin-post-edit',
        component: PostFormView,
      },
      {
        path: '/admin/news',
        name: 'admin-news',
        component: { template: '<div />' },
      },
      {
        path: '/admin/announcements',
        name: 'admin-announcements',
        component: { template: '<div />' },
      },
    ],
  })
  await router.push(routePath)
  await router.isReady()

  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser([
      'portal-posts.read',
      'portal-posts.create',
      'portal-posts.update',
      'portal-posts.publish',
    ]),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return mount(PostFormView, {
    global: {
      plugins: [pinia, router, [VueQueryPlugin, { queryClient }]],
      stubs: {
        RichTextEditor: {
          props: ['modelValue'],
          emits: ['update:modelValue'],
          template:
            '<textarea data-testid="editor-stub" :value="modelValue" />',
        },
        MediaLibraryDialog: true,
      },
    },
  })
}

describe('PostFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    resetDraftMediaPreviewsForTest()
  })

  it('omits slug on CreatePostInput and shows announcement fields for PENGUMUMAN', async () => {
    const createdPost = {
      id: 'post-1',
      type: 'PENGUMUMAN' as const,
      title: 'Libur Semester',
      slug: 'libur-semester',
      summary: 'Ringkasan',
      body: '<p>Isi</p>',
      status: 'DRAFT' as const,
      authorId: 'u-1',
      authorName: 'Admin',
      tags: [],
      version: 1,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(postApi.create).mockResolvedValue(createdPost)
    vi.mocked(postApi.get).mockResolvedValue(createdPost)

    const wrapper = await mountPostForm('/admin/content/new/PENGUMUMAN')
    await flushPromises()

    expect(wrapper.text()).toContain('Berlaku hingga')

    const titleInput = wrapper.find('input[name="title"]')
    await titleInput.setValue('Libur Semester')
    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan draf'))
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(postApi.create).toHaveBeenCalledTimes(1)
    const sentPayload = vi.mocked(postApi.create).mock.calls[0]?.[0]
    expect(sentPayload?.title).toBe('Libur Semester')
    expect(sentPayload?.type).toBe('PENGUMUMAN')
    expect('slug' in (sentPayload ?? {})).toBe(false)
  })

  it('displays top-level 422 missingFields checklist and draft cover previewUrl on edit', async () => {
    rememberDraftMediaPreview('cover-1', 'https://s3.local/draft-cover')
    vi.mocked(postApi.get).mockResolvedValue({
      id: 'post-2',
      type: 'BERITA',
      title: 'Berita Draft',
      slug: 'berita-draft',
      summary: '',
      body: '',
      status: 'DRAFT',
      coverFileId: 'cover-1',
      coverAltText: 'Sampul',
      coverImageUrl: '/portal/public/media/cover-1',
      authorId: 'u-1',
      authorName: 'Admin',
      tags: [],
      version: 2,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    })
    const missingBody: Record<string, unknown> = {
      statusCode: 422,
      code: 'INCOMPLETE_CONTENT',
      message: 'Konten belum lengkap',
      data: { missingFields: ['summary', 'categoryId'] },
    }
    vi.mocked(postApi.publish).mockRejectedValue(
      new ServiceRequestError(422, missingBody, 'INCOMPLETE_CONTENT'),
    )
    vi.mocked(postApi.update).mockResolvedValue({
      id: 'post-2',
      type: 'BERITA',
      title: 'Berita Draft',
      slug: 'berita-draft',
      summary: '',
      body: '',
      status: 'DRAFT',
      coverFileId: 'cover-1',
      coverAltText: 'Sampul',
      coverImageUrl: '/portal/public/media/cover-1',
      authorId: 'u-1',
      authorName: 'Admin',
      tags: [],
      version: 2,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    })

    const wrapper = await mountPostForm('/admin/content/post-2')
    await flushPromises()

    const coverImg = wrapper.find('img[alt="Sampul"]')
    expect(coverImg.exists()).toBe(true)
    expect(coverImg.attributes('src')).toBe('https://s3.local/draft-cover')

    const publishBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Terbitkan'))
    await publishBtn?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Belum bisa diterbitkan')
    expect(wrapper.text()).toContain('Ringkasan')
    expect(wrapper.text()).toContain('Kategori')
  })

  it('offers a retry instead of an empty form when the article fails to load', async () => {
    vi.mocked(postApi.get).mockRejectedValue(new Error('offline'))
    const wrapper = await mountPostForm('/admin/content/post-9')
    await flushPromises()

    expect(wrapper.find('[data-testid="editor-stub"]').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Simpan')

    await wrapper.get('[role="alert"] button').trigger('click')
    await flushPromises()
    expect(postApi.get).toHaveBeenCalledTimes(2)
  })
})
