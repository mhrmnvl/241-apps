// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { buttonNamed } from '@/test/buttonNamed'
import { agendaApi } from '../api/agendaApi'
import PublicAgendaListView from './PublicAgendaListView.vue'

afterEach(() => vi.restoreAllMocks())

it('keeps the chosen period pressed', async () => {
  vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
    data: [],
    meta: { page: 1, limit: 12, total: 0 },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/agenda', component: PublicAgendaListView }],
  })
  await router.push('/agenda')
  const wrapper = mount(PublicAgendaListView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
  const pressed = (name: string) =>
    buttonNamed(wrapper, name).attributes('aria-pressed')

  expect(pressed('Akan datang')).toBe('true')
  await buttonNamed(wrapper, 'Sudah berlangsung').trigger('click')
  await flushPromises()
  expect(pressed('Akan datang')).toBe('false')
  expect(pressed('Sudah berlangsung')).toBe('true')
})
