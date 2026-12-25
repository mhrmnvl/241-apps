// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { catalogService } from '../services/catalogService'
import TitleDetailView from './TitleDetailView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => false }),
}))

it('says that the copies failed to load instead of showing none', async () => {
  vi.spyOn(catalogService, 'listCategories').mockResolvedValue([])
  vi.spyOn(catalogService, 'getTitle').mockResolvedValue({
    id: 'title-1',
    categoryId: 'cat-1',
    categoryName: 'Fiqih',
    title: 'Fiqih Sunnah',
    author: 'Sayyid Sabiq',
    publisher: 'Pena',
    publishYear: 2024,
    isbn: '978-1',
    ddcCode: '2X4',
    shelfLocation: 'A-1',
    language: 'id',
    description: null,
    totalCopies: 3,
    availableCopies: 2,
    createdAt: '2026-12-08T00:00:00Z',
    updatedAt: '2026-12-08T00:00:00Z',
  })
  vi.spyOn(catalogService, 'listCopies').mockRejectedValue(new Error('offline'))
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/titles/:id', component: TitleDetailView }],
  })
  await router.push('/titles/title-1')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(TitleDetailView, {
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()

  expect(wrapper.text()).toContain('Fiqih Sunnah')
  expect(wrapper.text()).toContain('Daftar eksemplar belum bisa dimuat')
  expect(wrapper.text()).not.toContain('Belum ada eksemplar')
})
