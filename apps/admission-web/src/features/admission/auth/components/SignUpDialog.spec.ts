// @vitest-environment happy-dom
import type * as VueRouter from 'vue-router'
import { flushPromises, mount } from '@vue/test-utils'
import type { VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import { authApi, authService } from '@mts241alikhlash/platform/auth'
import { createTestPlugins } from '@/test/testUtils'
import * as referenceApi from '../../shared/api/referenceApi'
import * as publicAuthApi from '../api/publicAuthApi'
import SignUpDialog from './SignUpDialog.vue'

const pushMock = vi.fn().mockResolvedValue(undefined)

vi.mock('vue-router', async (importOriginal) => {
  const actual = await importOriginal<typeof VueRouter>()
  return {
    ...actual,
    RouterLink: { template: '<a><slot /></a>' },
    useRouter: () => ({ push: pushMock }),
  }
})

const passthrough = { template: '<div><slot /></div>' }
const selectStubs = {
  Select: {
    props: ['modelValue', 'disabled'],
    emits: ['update:modelValue'],
    template:
      '<select :value="modelValue" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
  },
  SelectTrigger: { template: '<span />' },
  SelectValue: { template: '<span />' },
  SelectContent: { template: '<slot />' },
  SelectItem: {
    props: ['value'],
    template: '<option :value="value"><slot /></option>',
  },
}

const grades = [
  { id: 'g7', level: 7, name: 'Kelas 7' },
  { id: 'g8', level: 8, name: 'Kelas 8' },
]

function mountDialog() {
  const { plugins } = createTestPlugins()
  return mount(SignUpDialog, {
    props: { modelValue: true },
    global: {
      plugins,
      stubs: {
        Dialog: passthrough,
        DialogContent: passthrough,
        DialogBody: passthrough,
        DialogHeader: passthrough,
        DialogTitle: passthrough,
        DialogDescription: passthrough,
        ...selectStubs,
      },
    },
  })
}

async function fillValidForm(
  wrapper: VueWrapper,
  admissionType: 'NEW' | 'TRANSFER' = 'NEW',
  gradeId = 'g7',
) {
  await wrapper.get('input[name="fullName"]').setValue('Ahmad Fauzi')
  await wrapper.get('input[name="email"]').setValue('ahmad@example.com')
  await wrapper.get('input[name="password"]').setValue('rahasia panjang')
  await wrapper.get('input[name="passwordConfirm"]').setValue('rahasia panjang')
  const selects = wrapper.findAll('select')
  await selects[0]?.setValue(admissionType)
  await selects[1]?.setValue(gradeId)
}

describe('SignUpDialog', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    pushMock.mockClear()
    vi.spyOn(referenceApi, 'getGrades').mockResolvedValue(grades)
    vi.spyOn(authService, 'loginUser').mockResolvedValue({
      accessToken: 'token-1',
      user: {
        id: 'u1',
        username: 'ahmad@example.com',
        isActive: true,
        name: 'Ahmad Fauzi',
        roles: [],
        permissions: ['admissions.apply'],
      },
    })
    vi.spyOn(authApi, 'googleStartUrl').mockReturnValue(
      '/auth/google?intent=signup',
    )
  })

  it('renders 4 account fields and 2 placement selects with NO phone field', async () => {
    const wrapper = mountDialog()
    await flushPromises()

    expect(wrapper.findAll('input')).toHaveLength(4)
    expect(wrapper.findAll('select')).toHaveLength(2)
    expect(wrapper.find('input[name="phone"]').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('No. HP')
    expect(wrapper.findAll('option').map((o) => o.text())).toContain('VII')
    wrapper.unmount()
  })

  it('requires both admissionType and targetGradeId for both NEW and TRANSFER', async () => {
    const registerSpy = vi.spyOn(publicAuthApi, 'registerApplicant')
    const wrapper = mountDialog()
    await flushPromises()

    await wrapper.get('input[name="fullName"]').setValue('Ahmad Fauzi')
    await wrapper.get('input[name="email"]').setValue('ahmad@example.com')
    await wrapper.get('input[name="password"]').setValue('rahasia panjang')
    await wrapper
      .get('input[name="passwordConfirm"]')
      .setValue('rahasia panjang')
    await wrapper.findAll('select')[0]?.setValue('TRANSFER')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.text()).toContain('Tingkat kelas wajib dipilih')
    expect(registerSpy).not.toHaveBeenCalled()
    wrapper.unmount()
  })

  it('registers with NEW/TRANSFER + targetGradeId, auto-logs in, closes, and navigates to applicant-form', async () => {
    const registerSpy = vi
      .spyOn(publicAuthApi, 'registerApplicant')
      .mockResolvedValue({
        id: 'app-1',
        username: 'ahmad@example.com',
        registrationNumber: 'PSB2026-0001',
      })

    const wrapper = mountDialog()
    await flushPromises()
    await fillValidForm(wrapper, 'TRANSFER', 'g8')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(registerSpy).toHaveBeenCalledWith({
      fullName: 'Ahmad Fauzi',
      email: 'ahmad@example.com',
      password: 'rahasia panjang',
      passwordConfirm: 'rahasia panjang',
      admissionType: 'TRANSFER',
      targetGradeId: 'g8',
    })
    expect(authService.loginUser).toHaveBeenCalledWith({
      login: 'ahmad@example.com',
      password: 'rahasia panjang',
    })
    expect(wrapper.emitted('update:modelValue')).toEqual([[false]])
    expect(pushMock).toHaveBeenCalledWith({ name: 'applicant-form' })
    wrapper.unmount()
  })

  it('tells a taken email apart from a full wave and too many attempts', async () => {
    const registerSpy = vi
      .spyOn(publicAuthApi, 'registerApplicant')
      .mockRejectedValueOnce(
        new ServiceRequestError(409, { code: 'EMAIL_ALREADY_REGISTERED' }),
      )
      .mockRejectedValueOnce(
        new ServiceRequestError(409, { code: 'WAVE_FULL' }),
      )
      .mockRejectedValueOnce(
        new ServiceRequestError(429, { code: 'TOO_MANY_REQUESTS' }),
      )

    const wrapper = mountDialog()
    await flushPromises()
    await fillValidForm(wrapper)

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.get('input[name="email"]').attributes('aria-invalid')).toBe(
      'true',
    )
    expect(wrapper.text()).toContain('Email ini sudah terdaftar')
    expect(pushMock).not.toHaveBeenCalled()

    await wrapper.get('input[name="email"]').setValue('baru@example.com')
    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.text()).toContain('Kuota gelombang ini sudah penuh')
    expect(wrapper.text()).not.toContain('Email ini sudah terdaftar')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(registerSpy).toHaveBeenCalledTimes(3)
    expect(wrapper.text()).toContain('Terlalu banyak percobaan')
    wrapper.unmount()
  })

  it('shows grades load error with retry button', async () => {
    vi.spyOn(referenceApi, 'getGrades')
      .mockRejectedValueOnce(new Error('network'))
      .mockResolvedValueOnce(grades)

    const wrapper = mountDialog()
    await flushPromises()

    expect(wrapper.text()).toContain('Daftar tingkat kelas belum bisa dimuat')
    const retry = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Coba lagi'))
    await retry?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).not.toContain(
      'Daftar tingkat kelas belum bisa dimuat',
    )
    expect(wrapper.findAll('option').map((o) => o.text())).toContain('VII')
    wrapper.unmount()
  })
})
