// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import RdmSettingView from './RdmSettingView.vue'
import { rdmApi } from '../api/rdmApi'

const permissionsState = vi.hoisted(() => ({
  granted: new Set<string>([
    'assessment-settings.read',
    'assessment-settings.update',
  ]),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => permissionsState.granted.has(perm),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), warning: vi.fn() },
}))

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(RdmSettingView, {
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('RdmSettingView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissionsState.granted = new Set([
      'assessment-settings.read',
      'assessment-settings.update',
    ])
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('loads settings, prevents SAS/Sumatif overlap, and saves updated settings', async () => {
    vi.spyOn(rdmApi, 'getSettings').mockResolvedValue({
      sumatifTypes: ['DAILY', 'ASSIGNMENT'],
      sasType: 'FINAL',
    })
    const updateSpy = vi.spyOn(rdmApi, 'updateSettings').mockResolvedValue({
      sumatifTypes: ['DAILY', 'ASSIGNMENT', 'PRACTICAL'],
      sasType: 'FINAL',
    })

    const wrapper = mountView()
    await flushPromises()

    const checkboxes = wrapper.findAll('button[role="checkbox"]')
    expect(checkboxes).toHaveLength(5)
    expect(checkboxes[4]?.attributes('disabled')).toBeDefined()

    await checkboxes[2]?.trigger('click')
    await flushPromises()

    const form = wrapper.find('form#rdm-setting-form')
    await form.trigger('submit')
    await flushPromises()

    expect(updateSpy).toHaveBeenCalledWith({
      sumatifTypes: ['DAILY', 'ASSIGNMENT', 'PRACTICAL'],
      sasType: 'FINAL',
    })
    wrapper.unmount()
  })

  it('renders read-only controls when assessment-settings.update is missing and retries on load error', async () => {
    permissionsState.granted = new Set(['assessment-settings.read'])
    const getSpy = vi
      .spyOn(rdmApi, 'getSettings')
      .mockRejectedValueOnce(new Error('network'))
      .mockResolvedValueOnce({
        sumatifTypes: ['DAILY'],
        sasType: 'FINAL',
      })

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Gagal memuat pengaturan RDM.')
    const retryBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Coba Lagi'))
    await retryBtn?.trigger('click')
    await flushPromises()

    expect(getSpy).toHaveBeenCalledTimes(2)
    expect(
      wrapper
        .findAll('button')
        .some((b) => b.text().includes('Simpan Pengaturan')),
    ).toBe(false)
    expect(
      wrapper
        .findAll('button[role="checkbox"]')
        .every((cb) => cb.attributes('disabled') !== undefined),
    ).toBe(true)
    wrapper.unmount()
  })
})
