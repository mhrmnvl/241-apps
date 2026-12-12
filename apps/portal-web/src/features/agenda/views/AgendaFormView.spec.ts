// @vitest-environment jsdom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { makeTestUser } from '@/__tests__/fixtures'
import { agendaApi } from '../api/agendaApi'
import AgendaFormView from './AgendaFormView.vue'

vi.mock('../api/agendaApi', () => ({
  agendaApi: {
    list: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    remove: vi.fn(),
    listPublic: vi.fn(),
    getPublicBySlug: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

async function mountAgendaForm(routePath: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/agenda',
        name: 'admin-agenda',
        component: { template: '<div />' },
      },
      {
        path: '/admin/agenda/new',
        name: 'admin-agenda-new',
        component: AgendaFormView,
      },
      {
        path: '/admin/agenda/:id',
        name: 'admin-agenda-edit',
        component: AgendaFormView,
      },
    ],
  })
  await router.push(routePath)
  await router.isReady()

  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser([
      'portal-agendas.read',
      'portal-agendas.create',
      'portal-agendas.update',
      'portal-agendas.publish',
    ]),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  return mount(AgendaFormView, {
    global: {
      plugins: [pinia, router, [VueQueryPlugin, { queryClient }]],
      stubs: {
        RichTextEditor: {
          props: ['modelValue'],
          emits: ['update:modelValue'],
          template:
            '<textarea data-testid="agenda-editor-stub" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
        },
        DatePicker: {
          props: ['modelValue'],
          emits: ['update:modelValue'],
          template:
            '<input data-testid="date-picker-stub" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
        },
      },
    },
  })
}

describe('AgendaFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('rejects endTime <= startTime via Zod and omits slug on CreateAgendaInput', async () => {
    const created = {
      id: 'ag-1',
      authorId: 'u-1',
      title: 'Rapat Orang Tua',
      slug: 'rapat-orang-tua',
      description: '<p>Agenda rapat</p>',
      startTime: '2026-12-20T01:00:00.000Z',
      endTime: '2026-12-20T05:00:00.000Z',
      location: 'Aula Madrasah',
      status: 'DRAFT' as const,
      version: 1,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(agendaApi.create).mockResolvedValue(created)
    vi.mocked(agendaApi.get).mockResolvedValue(created)

    const wrapper = await mountAgendaForm('/admin/agenda/new')
    await flushPromises()

    await wrapper.find('input[name="title"]').setValue('Rapat Orang Tua')
    await wrapper.find('input[name="location"]').setValue('Aula Madrasah')

    const datePickers = wrapper.findAll('[data-testid="date-picker-stub"]')
    await datePickers[0]?.setValue('2026-12-20')
    await datePickers[1]?.setValue('2026-12-20')
    await wrapper.find('#agenda-start-time').setValue('12:00')
    await wrapper.find('#agenda-end-time').setValue('09:00')

    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(agendaApi.create).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Waktu selesai harus setelah waktu mulai')

    await wrapper.find('#agenda-start-time').setValue('08:00')
    await wrapper.find('#agenda-end-time').setValue('12:00')
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(agendaApi.create).toHaveBeenCalledTimes(1)
    const sent = vi.mocked(agendaApi.create).mock.calls[0]?.[0]
    expect(sent?.title).toBe('Rapat Orang Tua')
    expect('slug' in (sent ?? {})).toBe(false)
  })

  it('shows 409 conflict banner on version mismatch during publish', async () => {
    const existing = {
      id: 'ag-2',
      authorId: 'u-1',
      title: 'Wisuda Tahfidz',
      slug: 'wisuda-tahfidz',
      description: '<p>Wisuda</p>',
      startTime: '2026-12-25T01:00:00.000Z',
      endTime: '2026-12-25T05:00:00.000Z',
      location: 'Lapangan',
      status: 'DRAFT' as const,
      version: 4,
      createdAt: '2026-12-12T00:00:00Z',
      updatedAt: '2026-12-12T00:00:00Z',
    }
    vi.mocked(agendaApi.get).mockResolvedValue(existing)
    vi.mocked(agendaApi.update).mockResolvedValue(existing)
    vi.mocked(agendaApi.publish).mockRejectedValue(
      new ServiceRequestError(409, { message: 'Version mismatch' }),
    )

    const wrapper = await mountAgendaForm('/admin/agenda/ag-2')
    await flushPromises()

    const publishBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Terbitkan'))
    await publishBtn?.trigger('click')
    await flushPromises()

    expect(agendaApi.publish).toHaveBeenCalledWith('ag-2', { version: 4 })
    expect(wrapper.text()).toContain('Konflik pembaruan')
  })
})
