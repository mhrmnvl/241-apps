// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { buttonNamed } from '@/test/buttonNamed'
import { landingApi } from '@/features/landing/api/landingApi'
import { SAMPLE_CALENDAR_ENTRIES } from '@/test/academicParts'
import { agendaApi } from '../api/agendaApi'
import PublicAgendaListView from './PublicAgendaListView.vue'

const AGENDA_PATH = '/agenda'

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['Date'], now: new Date('2026-12-31T01:00:00Z') })
  vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
    data: [],
    meta: { page: 1, limit: 12, total: 0 },
  })
  vi.spyOn(landingApi, 'getSchoolProfile').mockRejectedValue(new Error('down'))
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

async function openAgenda() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: AGENDA_PATH, component: PublicAgendaListView }],
  })
  await router.push(AGENDA_PATH)
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(PublicAgendaListView, {
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

it('keeps the chosen period pressed', async () => {
  const wrapper = await openAgenda()
  const pressed = (name: string) =>
    buttonNamed(wrapper, name).attributes('aria-pressed')

  expect(pressed('Akan datang')).toBe('true')
  await buttonNamed(wrapper, 'Sudah berlangsung').trigger('click')
  await flushPromises()
  expect(pressed('Akan datang')).toBe('false')
  expect(pressed('Sudah berlangsung')).toBe('true')
})

it('lists the academic calendar of the chosen period under its own name', async () => {
  vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue({
    editorial: {
      hero: {
        headline: '',
        description: '',
        primaryCtaLabel: '',
        primaryCtaUrl: '',
        slides: [],
      },
      about: {},
    },
    academic: {
      classroomCount: 0,
      classrooms: [],
      curricula: [],
      extracurriculars: [],
      grades: [],
      subjectCount: 0,
      calendar: SAMPLE_CALENDAR_ENTRIES,
    },
    syncedAt: '',
  })
  const wrapper = await openAgenda()
  const part = () => wrapper.get('.academic-entries').text()
  expect(part()).toContain('Kalender akademik')
  expect(part()).toContain('Libur Akhir Tahun')
  expect(part()).not.toContain('Pembagian Rapor')
  await buttonNamed(wrapper, 'Sudah berlangsung').trigger('click')
  await flushPromises()
  expect(part()).toContain('Pembagian Rapor')
  expect(part()).toContain('19 Desember 2026, 08.00 sampai 11.00')
  expect(part()).not.toContain('Libur Akhir Tahun')
})

it('has no academic part when that app does not answer', async () => {
  expect((await openAgenda()).find('.academic-entries').exists()).toBe(false)
})
