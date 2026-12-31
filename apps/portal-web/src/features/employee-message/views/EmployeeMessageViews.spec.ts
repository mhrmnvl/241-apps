// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { AppCombobox } from '@mts241alikhlash/ui'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { makeTestUser } from '@/test/fixtures'
import { employeeMessageApi } from '../api/employeeMessageApi'
import { portalEmployeeMessageRoutes } from '../routes'
import type { EmployeeMessageAdmin } from '../types'

vi.mock('../api/employeeMessageApi', () => ({
  employeeMessageApi: {
    list: vi.fn(),
    listEmployees: vi.fn(),
    get: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    publish: vi.fn(),
    unpublish: vi.fn(),
    archive: vi.fn(),
    restore: vi.fn(),
    remove: vi.fn(),
  },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const message: EmployeeMessageAdmin = {
  id: 'message-1',
  employeeId: 'employee-1',
  employeeName: 'Aisyah',
  employeePosition: 'Guru',
  message: 'Rajin membaca.',
  status: 'DRAFT',
  version: 0,
  createdAt: '2026-12-01T00:00:00Z',
  updatedAt: '2026-12-01T00:00:00Z',
}

async function open(path: string) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: portalEmployeeMessageRoutes,
  })
  await router.push(path)
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser(
    makeTestUser(
      ['read', 'create', 'update', 'delete', 'publish'].map(
        (action) => `portal-employee-messages.${action}`,
      ),
    ),
  )
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })
  const wrapper = mount(
    defineComponent({
      render: () => h(TooltipProvider, null, () => h(RouterView)),
    }),
    { global: { plugins: [pinia, router, [VueQueryPlugin, { queryClient }]] } },
  )
  await flushPromises()
  return { wrapper, router }
}

async function press(wrapper: VueWrapper, label: string) {
  const button = wrapper.findAll('button').find((item) => item.text() === label)
  await button?.trigger('click')
  await flushPromises()
}

describe('employee messages', () => {
  beforeEach(() => {
    vi.resetAllMocks()
    vi.mocked(employeeMessageApi.get).mockResolvedValue(message)
    vi.mocked(employeeMessageApi.listEmployees).mockResolvedValue([
      { id: 'employee-1', name: 'Aisyah', position: 'Guru' },
      { id: 'employee-2', name: 'Budi' },
    ])
  })

  it('shows who left the list of employees', async () => {
    vi.mocked(employeeMessageApi.list).mockResolvedValue({
      data: [
        message,
        {
          ...message,
          id: 'message-2',
          employeeName: null,
          employeePosition: null,
        },
      ],
      meta: { total: 2, page: 1, limit: 10 },
    })
    const { wrapper } = await open('/admin/employee-messages')
    expect(wrapper.text()).toContain('Aisyah')
    expect(wrapper.text()).toContain('Tidak ada di daftar pegawai')
  })

  it('stores the chosen employee with the message', async () => {
    vi.mocked(employeeMessageApi.create).mockResolvedValue(message)
    const { wrapper, router } = await open('/admin/employee-messages/new')
    await press(wrapper, 'Simpan')
    expect(wrapper.text()).toContain('Pilih pegawai.')
    expect(wrapper.text()).toContain('Pesan wajib diisi.')
    expect(employeeMessageApi.create).not.toHaveBeenCalled()

    const picker = wrapper.getComponent(AppCombobox)
    expect(picker.props('options')).toEqual([
      { value: 'employee-1', label: 'Aisyah, Guru' },
      { value: 'employee-2', label: 'Budi' },
    ])
    picker.vm.$emit('update:modelValue', 'employee-1')
    await wrapper.get('textarea').setValue(' Rajin membaca. ')
    await press(wrapper, 'Simpan')
    expect(employeeMessageApi.create).toHaveBeenCalledWith({
      employeeId: 'employee-1',
      message: 'Rajin membaca.',
    })
    expect(router.currentRoute.value.path).toBe(
      '/admin/employee-messages/message-1',
    )
  })

  it('keeps the employee of a message that exists', async () => {
    const { wrapper } = await open('/admin/employee-messages/message-1')
    const picker = wrapper.getComponent(AppCombobox)
    expect(picker.props('disabled')).toBe(true)
    expect(picker.text()).toContain('Aisyah, Guru')
  })

  it('offers another try when the employees do not come', async () => {
    vi.mocked(employeeMessageApi.listEmployees).mockRejectedValueOnce(
      new Error('offline'),
    )
    const { wrapper } = await open('/admin/employee-messages/new')
    expect(wrapper.text()).toContain('Daftar pegawai tidak bisa dibuka.')
    await press(wrapper, 'Coba lagi')
    expect(wrapper.getComponent(AppCombobox).props('disabled')).toBe(false)
  })
})
