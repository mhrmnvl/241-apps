// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/__tests__/fixtures'
import { pageApi } from '../api/pageApi'
import PageFormView from './PageFormView.vue'

vi.mock('../api/pageApi', () => ({
  pageApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    remove: vi.fn(),
    getPublic: vi.fn(),
    listNavigation: vi.fn(),
    listPublicNavigation: vi.fn(),
    createNavItem: vi.fn(),
    updateNavItem: vi.fn(),
    reorderNavItems: vi.fn(),
    removeNavItem: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

async function mountPageForm(routePath: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/pages',
        name: 'admin-pages',
        component: { template: '<div />' },
      },
      {
        path: '/admin/pages/new',
        name: 'admin-page-new',
        component: PageFormView,
      },
      {
        path: '/admin/pages/:id',
        name: 'admin-page-edit',
        component: PageFormView,
      },
    ],
  })
  await router.push(routePath)
  await router.isReady()

  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser([
      'portal-pages.read',
      'portal-pages.create',
      'portal-pages.update',
      'portal-pages.publish',
    ]),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return mount(PageFormView, {
    global: {
      plugins: [pinia, router, [VueQueryPlugin, { queryClient }]],
      stubs: {
        RichTextEditor: {
          props: ['modelValue'],
          emits: ['update:modelValue'],
          template:
            '<textarea data-testid="page-editor-stub" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
        },
      },
    },
  })
}

describe('PageFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('omits slug on CreatePageInput', async () => {
    const created = {
      id: 'pg-1',
      authorId: 'u-1',
      title: 'Visi & Misi',
      slug: 'visi-misi',
      body: '<p>Isi visi</p>',
      status: 'DRAFT' as const,
      version: 1,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(pageApi.create).mockResolvedValue(created)
    vi.mocked(pageApi.get).mockResolvedValue(created)

    const wrapper = await mountPageForm('/admin/pages/new')
    await flushPromises()

    await wrapper.find('input[name="title"]').setValue('Visi & Misi')
    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(pageApi.create).toHaveBeenCalledTimes(1)
    const sent = vi.mocked(pageApi.create).mock.calls[0]?.[0]
    expect(sent?.title).toBe('Visi & Misi')
    expect('slug' in (sent ?? {})).toBe(false)
  })

  it('shows slugChanged forwarding warning, sends null for cleared meta fields, and handles 409 conflict', async () => {
    const existing = {
      id: 'pg-2',
      authorId: 'u-1',
      title: 'Sejarah',
      slug: 'sejarah',
      body: '<p>Sejarah madrasah</p>',
      metaTitle: 'Meta Lama',
      metaDescription: 'Desc Lama',
      status: 'PUBLISHED' as const,
      publishedAt: '2026-12-12T00:00:00Z',
      version: 3,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(pageApi.get).mockResolvedValue(existing)
    vi.mocked(pageApi.update).mockRejectedValue(
      new ServiceRequestError(409, { message: 'Version mismatch' }),
    )

    const wrapper = await mountPageForm('/admin/pages/pg-2')
    await flushPromises()

    const slugInput = wrapper.find('input[name="slug"]')
    expect(slugInput.exists()).toBe(true)
    await slugInput.setValue('sejarah-madrasah')
    await flushPromises()
    expect(wrapper.text()).toContain('Alamat lama akan tetap mengarah ke sini')

    await wrapper.find('input[name="metaTitle"]').setValue('')
    await wrapper.find('textarea[name="metaDescription"]').setValue('')

    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(pageApi.update).toHaveBeenCalledWith(
      'pg-2',
      expect.objectContaining({
        version: 3,
        slug: 'sejarah-madrasah',
        metaTitle: null,
        metaDescription: null,
      }),
    )
    expect(wrapper.text()).toContain('Halaman berubah di tempat lain')
  })
})
