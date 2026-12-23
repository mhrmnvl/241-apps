// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { ServiceRequestError } from '@/shared/api/clients'
import RdmPushDialog from './RdmPushDialog.vue'
import { rdmApi } from '../api/rdmApi'

const verifiedAccount = {
  configured: true,
  username: 'guru',
  verifiedAt: '2026-12-12T08:00:00Z',
}

async function openDialog() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(RdmPushDialog, {
    props: {
      open: false,
      teachingAssignmentId: 'ta-1',
      title: 'Informatika · IX-A',
    },
    attachTo: document.body,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { DialogPortal: { template: '<div><slot /></div>' } },
    },
  })
  await wrapper.setProps({ open: true })
  await flushPromises()
  return wrapper
}

describe('RdmPushDialog', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('saves unverified RDM account credentials via Zod 4 form before allowing push', async () => {
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: true,
      username: null,
      verifiedAt: null,
    })
    const saveSpy = vi
      .spyOn(rdmApi, 'saveAccount')
      .mockResolvedValue(verifiedAccount)

    const wrapper = await openDialog()

    expect(
      wrapper.findAll('button').find((b) => b.text().trim() === 'Kirim'),
    ).toBeUndefined()

    const inputs = wrapper.findAll('form#rdm-account-form input')
    await inputs[0]?.setValue('guru.inf')
    await inputs[1]?.setValue('rahasia')
    await wrapper.find('form#rdm-account-form').trigger('submit')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledWith({
      username: 'guru.inf',
      password: 'rahasia',
    })
    expect(
      wrapper.findAll('button').find((b) => b.text().trim() === 'Kirim'),
    ).toBeDefined()
    wrapper.unmount()
  })

  it('handles resend confirmation and renders differences table on compare failure', async () => {
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue(verifiedAccount)
    const pushSpy = vi
      .spyOn(rdmApi, 'push')
      .mockRejectedValueOnce(
        new ServiceRequestError(409, {
          code: 'RDM_ALREADY_SENT',
        }),
      )
      .mockResolvedValueOnce({
        status: 'FAILED',
        step: 'compare',
        refusal: {
          code: 'RDM_SCORES_DIFFER',
          message: 'Rdm scores differ',
          data: { count: 1 },
        },
        written: 0,
        unsentChanges: true,
        differences: [{ studentName: 'Budi', app: 66, rdm: 65 }],
      })

    const wrapper = await openDialog()

    const sendBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim')
    await sendBtn?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('capaian yang diedit di RDM')

    const resendBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Kirim Ulang')
    await resendBtn?.trigger('click')
    await flushPromises()

    expect(pushSpy).toHaveBeenLastCalledWith('ta-1', true)
    expect(wrapper.text()).toMatch(
      /Cek nilai rapor:\s+Nilai rapor di RDM berbeda dengan aplikasi untuk 1 siswa\./,
    )
    expect(wrapper.text()).toContain('Budi')
    wrapper.unmount()
  })
})
