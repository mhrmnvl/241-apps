// @vitest-environment happy-dom
import { ActionCell } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import AnnouncementListView from './AnnouncementListView.vue'

const mocks = vi.hoisted(() => ({
  listAnnouncements: vi.fn(),
  createAnnouncement: vi.fn(),
  updateAnnouncement: vi.fn(),
  deleteAnnouncement: vi.fn(),
  publishAnnouncement: vi.fn(),
  listWaves: vi.fn(),
}))

vi.mock('../api/announcementApi', () => ({
  listAnnouncements: mocks.listAnnouncements,
  createAnnouncement: mocks.createAnnouncement,
  updateAnnouncement: mocks.updateAnnouncement,
  deleteAnnouncement: mocks.deleteAnnouncement,
  publishAnnouncement: mocks.publishAnnouncement,
}))

vi.mock('../../waves/api/waveApi', () => ({
  listWaves: mocks.listWaves,
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
}))

describe('AnnouncementListView', () => {
  beforeEach(() => {
    Object.values(mocks).forEach((fn) => fn.mockReset())
  })

  it('sends boolean isPublished query param and displays wave-scoped announcements', async () => {
    mocks.listWaves.mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    mocks.listAnnouncements.mockResolvedValue({
      data: [
        {
          id: 'ann-1',
          title: 'Jadwal Tes Gelombang 1',
          content: 'Dilaksanakan Senin',
          isPublished: false,
          publishedAt: null,
          waveId: 'w-1',
          wave: { id: 'w-1', code: 'G1', name: 'Gelombang 1' },
          createdAt: '2026-05-01T00:00:00Z',
          updatedAt: '2026-05-01T00:00:00Z',
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/admin/announcements', component: AnnouncementListView },
      ],
    })
    await router.push('/admin/announcements?isPublished=false')
    await router.isReady()

    const Host = defineComponent({
      components: { TooltipProvider, AnnouncementListView },
      template: '<TooltipProvider><AnnouncementListView /></TooltipProvider>',
    })
    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }], router] },
    })
    await flushPromises()

    expect(mocks.listAnnouncements).toHaveBeenCalledWith(
      expect.objectContaining({ isPublished: false }),
    )
    expect(wrapper.text()).toContain('Jadwal Tes Gelombang 1')
    expect(wrapper.text()).toContain('Gelombang 1')

    const dialog = { closeAlert: vi.fn(), setLoading: vi.fn() }
    wrapper.getComponent(ActionCell).vm.$emit('delete', dialog)
    await flushPromises()
    expect(mocks.deleteAnnouncement.mock.calls[0]?.[0]).toBe('ann-1')
    expect(dialog.closeAlert).toHaveBeenCalledOnce()
  }, 15_000)
})
