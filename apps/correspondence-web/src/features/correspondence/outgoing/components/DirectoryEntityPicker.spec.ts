// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { outgoingService } from '../services/outgoingService'
import DirectoryEntityPicker from './DirectoryEntityPicker.vue'

vi.mock('../services/outgoingService', () => ({
  outgoingService: {
    searchStudents: vi.fn(),
    searchEmployees: vi.fn(),
  },
}))

function mountPicker(
  entitySource: 'NONE' | 'STUDENT' | 'EMPLOYEE' | 'EMPLOYEES_MULTI',
  disabled = false,
) {
  return mount(DirectoryEntityPicker, {
    props: { entitySource, disabled },
    global: {
      plugins: [
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
}

describe('DirectoryEntityPicker', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(outgoingService.searchStudents).mockResolvedValue({
      items: [],
      degraded: false,
    })
    vi.mocked(outgoingService.searchEmployees).mockResolvedValue({
      items: [],
      degraded: false,
    })
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('shows non-blocking Indonesian warning when lookup returns degraded: true', async () => {
    vi.mocked(outgoingService.searchStudents).mockResolvedValue({
      items: [],
      degraded: true,
    })

    const wrapper = mountPicker('STUDENT')
    await flushPromises()

    const banner = wrapper.get('[data-testid="directory-degraded-alert"]')
    expect(banner.text()).toMatch(/terganggu|terbatas|manual/i)
    wrapper.unmount()
  })

  it('emits unescaped employee table HTML when multi-select employees are applied', async () => {
    vi.mocked(outgoingService.searchEmployees).mockResolvedValue({
      items: [
        {
          id: 'emp-1',
          userId: 'user-1',
          name: 'Ahmad & Budi',
          nip: '19800101',
          positions: ['Wakamad Kurikulum'],
        },
        {
          id: 'emp-2',
          userId: 'user-2',
          name: 'Siti Aminah',
          nip: null,
          positions: ['Guru Matematika'],
        },
      ],
      degraded: false,
    })

    const wrapper = mountPicker('EMPLOYEES_MULTI')
    await flushPromises()

    await wrapper
      .get('[data-testid="directory-employee-toggle-emp-1"]')
      .trigger('click')
    await wrapper
      .get('[data-testid="directory-employee-toggle-emp-2"]')
      .trigger('click')
    await wrapper
      .get('[data-testid="directory-apply-employees-button"]')
      .trigger('click')

    const emitted = wrapper.emitted('apply-employees-table')
    expect(emitted).toBeTruthy()
    const payload = emitted?.[0]?.[0] as { tableHtml: string } | undefined
    expect(payload?.tableHtml).toContain('<table><thead><tr><th>No</th>')
    expect(payload?.tableHtml).toContain('Ahmad &amp; Budi')
    expect(payload?.tableHtml).not.toContain('&lt;table&gt;')
    wrapper.unmount()
  })

  it('disables the search input when disabled prop is true', async () => {
    const wrapper = mountPicker('STUDENT', true)
    await flushPromises()

    const searchInput = wrapper.get('input[type="search"]')
    expect((searchInput.element as HTMLInputElement).disabled).toBe(true)
    wrapper.unmount()
  })
})
