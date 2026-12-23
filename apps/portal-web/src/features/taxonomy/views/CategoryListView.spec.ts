// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { toast } from 'vue-sonner'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import portalErrors from '@mts241alikhlash/web-shared/errors/portal.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/__tests__/fixtures'
import { taxonomyApi } from '../api/taxonomyApi'
import CategoryListView from './CategoryListView.vue'

addErrorSentences(portalErrors)

vi.mock('../api/taxonomyApi', () => ({
  taxonomyApi: {
    listCategories: vi.fn(),
    listPublicCategories: vi.fn(),
    createCategory: vi.fn(),
    updateCategory: vi.fn(),
    deleteCategory: vi.fn(),
    listTags: vi.fn(),
    listPublicTags: vi.fn(),
    createTag: vi.fn(),
    updateTag: vi.fn(),
    deleteTag: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

function mountCategories(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.setUser(makeTestUser(permissions))
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const Host = defineComponent({
    render: () => h(TooltipProvider, null, () => h(CategoryListView)),
  })
  return mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [pinia, [VueQueryPlugin, { queryClient }]],
      stubs: {
        CategoryFormDialog: {
          props: ['open', 'editing'],
          template: '<div data-testid="category-form-stub" />',
        },
      },
    },
  })
}

describe('CategoryListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(taxonomyApi.listCategories).mockResolvedValue([
      {
        id: 'cat-1',
        name: 'Prestasi',
        slug: 'prestasi',
        description: 'Kabar prestasi santri',
        displayOrder: 1,
        isActive: true,
      },
    ])
  })

  it('hides create button when lacking portal-categories.create permission', async () => {
    const wrapper = mountCategories(['portal-categories.read'])
    await flushPromises()

    expect(wrapper.find('[data-testid="add-category-button"]').exists()).toBe(
      false,
    )
    expect(wrapper.text()).toContain('Prestasi')
  })

  it('shows the Indonesian CATEGORY_IN_USE sentence with its count and titles', async () => {
    const conflictBody: Record<string, unknown> = {
      statusCode: 409,
      code: 'CATEGORY_IN_USE',
      message: 'Category is in use',
      data: { count: 2, sampleTitles: ['Judul A', 'Judul B'] },
    }
    vi.mocked(taxonomyApi.deleteCategory).mockRejectedValue(
      new ServiceRequestError(409, conflictBody, 'CATEGORY_IN_USE'),
    )

    const wrapper = mountCategories([
      'portal-categories.read',
      'portal-categories.create',
      'portal-categories.update',
      'portal-categories.delete',
    ])
    await flushPromises()

    expect(wrapper.find('[data-testid="add-category-button"]').exists()).toBe(
      true,
    )

    const actionCell = wrapper.findComponent(ActionCell)
    expect(actionCell.exists()).toBe(true)
    const closeAlert = vi.fn()
    const setLoading = vi.fn()
    actionCell.vm.$emit('delete', { closeAlert, setLoading })
    await flushPromises()

    expect(taxonomyApi.deleteCategory).toHaveBeenCalledWith('cat-1')
    expect(closeAlert).not.toHaveBeenCalled()
    expect(toast.error).toHaveBeenCalledWith(
      'Kategori masih dipakai oleh 2 konten, misalnya Judul A, Judul B. Nonaktifkan kategori ini jika tidak ingin dipakai lagi.',
    )
  })
})
