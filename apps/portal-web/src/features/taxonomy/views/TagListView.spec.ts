// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/__tests__/fixtures'
import { taxonomyApi } from '../api/taxonomyApi'
import TagListView from './TagListView.vue'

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

function mountTags(permissions: string[]) {
  const pinia = createPinia()
  setActivePinia(pinia)
  const auth = useAuthStore()
  auth.setUser(makeTestUser(permissions))
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const Host = defineComponent({
    render: () => h(TooltipProvider, null, () => h(TagListView)),
  })
  return mount(Host, {
    global: {
      plugins: [pinia, [VueQueryPlugin, { queryClient }]],
      stubs: {
        TagFormDialog: {
          props: ['open', 'editing'],
          template: '<div data-testid="tag-form-stub" />',
        },
      },
    },
  })
}

describe('TagListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(taxonomyApi.listTags).mockResolvedValue([
      { id: 'tag-1', name: 'Tahfidz', slug: 'tahfidz' },
    ])
  })

  it('renders tags and gates create button on portal-tags.create', async () => {
    const readOnly = mountTags(['portal-tags.read'])
    await flushPromises()
    expect(readOnly.text()).toContain('Tahfidz')
    expect(readOnly.find('[data-testid="add-tag-button"]').exists()).toBe(false)

    const editor = mountTags(['portal-tags.read', 'portal-tags.create'])
    await flushPromises()
    expect(editor.find('[data-testid="add-tag-button"]').exists()).toBe(true)
  })
})
