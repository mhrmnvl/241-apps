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

    const wrapper = mountView()
    await flushPromises()

    expect(getAccountSpy).not.toHaveBeenCalled()
    expect(wrapper.text()).not.toContain('Atur Akun')
    wrapper.unmount()
  })
})
