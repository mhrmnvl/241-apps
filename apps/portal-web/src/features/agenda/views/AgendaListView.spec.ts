// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/test/fixtures'
import { agendaApi } from '../api/agendaApi'
import type { AgendaAdmin } from '../types'
import AgendaListView from './AgendaListView.vue'

vi.mock('../api/agendaApi', () => ({
  agendaApi: {
    list: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    archive: vi.fn(),
    remove: vi.fn(),
    restore: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const published: AgendaAdmin = {
  id: 'agenda-1',
  title: 'Rapat Wali Murid',
  slug: 'rapat-wali-murid',
  description: '<p>Rapat</p>',
  startTime: '2026-12-12T01:00:00Z',
  endTime: '2026-12-12T03:00:00Z',
  location: 'Aula Madrasah',
  status: 'PUBLISHED',
  publishedAt: '2026-12-01T00:00:00Z',
  authorId: 'author-1',
  version: 3,
  createdAt: '2026-12-01T00:00:00Z',
  updatedAt: '2026-12-01T00:00:00Z',
  deletedAt: null,
}

async function mountList(agenda: AgendaAdmin) {
  vi.mocked(agendaApi.list).mockResolvedValue({
    data: [agenda],
    meta: { total: 1, page: 1, limit: 10 },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/admin/agenda', component: AgendaListView },
      {
        path: '/admin/agenda/new',
        name: 'admin-agenda-new',
        component: { template: '<div />' },
      },
      {
        path: '/admin/agenda/:id',
        name: 'admin-agenda-edit',
        component: { template: '<div />' },
      },
    ],
  })
  await router.push('/admin/agenda')
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser([
      'portal-agendas.read',
      'portal-agendas.create',
      'portal-agendas.update',
      'portal-agendas.publish',
      'portal-agendas.delete',
    ]),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const Host = defineComponent({
    render: () => h(TooltipProvider, null, () => h(AgendaListView)),
  })
  const wrapper = mount(Host, {
    global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

function rowActions(wrapper: VueWrapper) {
  return wrapper.getComponent(ActionCell).props('items') ?? []
}

async function runAction(wrapper: VueWrapper, label: string) {
  rowActions(wrapper)
    .find((item) => item.label === label)
    ?.onClick()
  await flushPromises()
}

describe('AgendaListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('lists the agenda and archives a published entry', async () => {
    vi.mocked(agendaApi.archive).mockResolvedValue(published)
    const wrapper = await mountList(published)
    expect(wrapper.text()).toContain('Rapat Wali Murid')
    expect(wrapper.text()).toContain('Aula Madrasah')

    await runAction(wrapper, 'Arsipkan')
    expect(agendaApi.archive).toHaveBeenCalledWith('agenda-1', { version: 3 })
  })

  it('offers no archive for a draft', async () => {
    const wrapper = await mountList({ ...published, status: 'DRAFT' })
    expect(rowActions(wrapper).map((item) => item.label)).toEqual(['Terbitkan'])
  })

  it('opens the trash and restores a removed entry', async () => {
    vi.mocked(agendaApi.restore).mockResolvedValue(published)
    const wrapper = await mountList({
      ...published,
      deletedAt: '2026-12-10T00:00:00Z',
    })
    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('Tempat sampah'))
      ?.trigger('click')
    await flushPromises()
    expect(agendaApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ includeDeleted: true }),
    )
    expect(wrapper.text()).toContain('Terhapus')
    expect(rowActions(wrapper).map((item) => item.label)).toEqual(['Pulihkan'])

    await runAction(wrapper, 'Pulihkan')
    expect(agendaApi.restore).toHaveBeenCalledWith('agenda-1')
  })
})
