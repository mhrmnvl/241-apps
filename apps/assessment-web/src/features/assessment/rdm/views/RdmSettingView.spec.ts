// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import RdmSettingView from './RdmSettingView.vue'
import { rdmApi } from '../api/rdmApi'

const permissionsState = vi.hoisted(() => ({
  granted: new Set<string>(['assessment-items.rdm']),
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
    permissionsState.granted = new Set(['assessment-items.rdm'])
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('shows unconfigured account setup action when RDM account has not been configured yet', async () => {
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: true,
      username: null,
      verifiedAt: null,
    })

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Belum diatur')
    expect(wrapper.text()).toContain('Atur Akun')
    wrapper.unmount()
  })

  it('distinguishes verified account state and saves updated credentials', async () => {
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: true,
      username: 'guru01',
      verifiedAt: '2026-12-16T07:00:00.000Z',
    })
    const saveAccountSpy = vi.spyOn(rdmApi, 'saveAccount').mockResolvedValue({
      configured: true,
      username: 'guru02',
      verifiedAt: '2026-12-16T08:00:00.000Z',
    })

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Terverifikasi')
    expect(wrapper.text()).toContain('guru01')

    const editBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Ubah'))
    await editBtn?.trigger('click')
    await flushPromises()

    const inputs = Array.from(
      document.body.querySelectorAll<HTMLInputElement>(
        'form#rdm-account-form input',
      ),
    )
    expect(inputs).toHaveLength(2)
    inputs[0].value = 'guru02'
    inputs[0].dispatchEvent(new Event('input', { bubbles: true }))
    inputs[1].value = 'secret123'
    inputs[1].dispatchEvent(new Event('input', { bubbles: true }))
    await flushPromises()

    const form = document.body.querySelector('form#rdm-account-form')
    form?.dispatchEvent(
      new Event('submit', { bubbles: true, cancelable: true }),
    )
    await flushPromises()

    expect(saveAccountSpy).toHaveBeenCalledWith({
      username: 'guru02',
      password: 'secret123',
    })
    wrapper.unmount()
  })

  it('hides account section when assessment-items.rdm permission is missing', async () => {
    permissionsState.granted = new Set(['assessment-settings.read'])
    const getAccountSpy = vi.spyOn(rdmApi, 'getAccount')
    vi.spyOn(rdmApi, 'getSettings').mockResolvedValue({
      summativeTypes: ['DAILY'],
      sasType: 'FINAL',
    })

    const wrapper = mountView()
    await flushPromises()

    expect(getAccountSpy).not.toHaveBeenCalled()
    expect(wrapper.text()).not.toContain('Atur Akun')
    wrapper.unmount()
  })

  describe('score types', () => {
    const setting = {
      summativeTypes: ['DAILY', 'ASSIGNMENT'],
      sasType: 'FINAL',
    } as const

    function row(wrapper: ReturnType<typeof mountView>, name: string) {
      return wrapper.get(
        `[role="checkbox"][aria-label="${name} untuk Sumatif"]`,
      )
    }

    beforeEach(() => {
      permissionsState.granted = new Set([
        'assessment-settings.read',
        'assessment-settings.update',
      ])
      vi.spyOn(rdmApi, 'getSettings').mockResolvedValue({
        summativeTypes: [...setting.summativeTypes],
        sasType: setting.sasType,
      })
    })

    it('saves the chosen types and never offers the SAS type for Sumatif', async () => {
      const update = vi
        .spyOn(rdmApi, 'updateSettings')
        .mockImplementation((payload) => Promise.resolve(payload))
      const wrapper = mountView()
      await flushPromises()

      expect(row(wrapper, 'Tugas').attributes('aria-checked')).toBe('true')
      expect(row(wrapper, 'ASAS').attributes('disabled')).toBeDefined()

      await row(wrapper, 'Tugas').trigger('click')
      await wrapper.get('form#rdm-setting-form').trigger('submit')
      await flushPromises()

      expect(update).toHaveBeenCalledWith({
        summativeTypes: ['DAILY'],
        sasType: 'FINAL',
      })
      wrapper.unmount()
    })

    it('takes the new SAS type out of Sumatif', async () => {
      const update = vi
        .spyOn(rdmApi, 'updateSettings')
        .mockImplementation((payload) => Promise.resolve(payload))
      const wrapper = mountView()
      await flushPromises()

      await wrapper.get('[role="radio"][value="DAILY"]').trigger('click')
      await wrapper.get('form#rdm-setting-form').trigger('submit')
      await flushPromises()

      expect(update).toHaveBeenCalledWith({
        summativeTypes: ['ASSIGNMENT'],
        sasType: 'DAILY',
      })
      wrapper.unmount()
    })

    it('cannot be saved without a type for Sumatif', async () => {
      const wrapper = mountView()
      await flushPromises()

      await row(wrapper, 'Tugas').trigger('click')
      await row(wrapper, 'Harian').trigger('click')
      await flushPromises()

      expect(
        wrapper
          .get('button[type="submit"][form="rdm-setting-form"]')
          .attributes('disabled'),
      ).toBeDefined()
      wrapper.unmount()
    })

    it('only shows the setting to someone who may not change it', async () => {
      permissionsState.granted = new Set(['assessment-settings.read'])
      const wrapper = mountView()
      await flushPromises()

      expect(row(wrapper, 'Tugas').attributes('disabled')).toBeDefined()
      expect(wrapper.find('button[type="submit"]').exists()).toBe(false)
      wrapper.unmount()
    })

    it('offers another try when the setting does not load', async () => {
      const load = vi
        .spyOn(rdmApi, 'getSettings')
        .mockRejectedValue(new Error('down'))
      const wrapper = mountView()
      await flushPromises()
      const before = load.mock.calls.length

      await wrapper
        .findAll('button')
        .find((button) => button.text().includes('Coba'))
        ?.trigger('click')

      expect(load.mock.calls.length).toBe(before + 1)
      expect(wrapper.find('form#rdm-setting-form').exists()).toBe(false)
      wrapper.unmount()
    })
  })
})
