// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { expect, it, vi } from 'vitest'
import ResetPasswordView from './ResetPasswordView.vue'
import ChangePasswordSection from '../../profile/components/ChangePasswordSection.vue'
import ForgotPasswordView from './ForgotPasswordView.vue'
import { configureAuth } from '../config'

it('labels the login with the configured text and keeps mobile keyboards from capitalising it', async () => {
  configureAuth({ usernameLabel: 'Username atau email' })
  const wrapper = mount(ForgotPasswordView, {
    global: {
      plugins: [createRouter({ history: createMemoryHistory(), routes: [] })],
    },
  })
  const input = wrapper.get('input[name="login"]')
  expect(
    wrapper.get(`label[for="${input.attributes('id')}"]`).text(),
  ).toContain('Username atau email')
  expect(wrapper.text()).toContain(
    'Masukkan Username atau email Anda untuk menerima tautan atur ulang kata sandi',
  )
  expect(input.attributes('autocapitalize')).toBe('none')
  expect(input.attributes('autocomplete')).toBe('username')
  expect(input.attributes('spellcheck')).toBe('false')
  const request = vi.fn().mockResolvedValue(
    new Response(JSON.stringify({ data: { success: true } }), {
      status: 200,
    }),
  )
  vi.stubGlobal('fetch', request)
  try {
    await input.setValue('  Guru@Example.org  ')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(request).toHaveBeenCalledWith(
      expect.stringContaining('/auth/forgot-password'),
      expect.objectContaining({
        body: JSON.stringify({ login: 'Guru@Example.org' }),
      }),
    )
  } finally {
    vi.unstubAllGlobals()
    wrapper.unmount()
  }
})

for (const reset of [true, false]) {
  it(`validates the ${reset ? 'reset' : 'change'} password and shows the server verdict under the field`, async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [{ path: '/reset-password', component: ResetPasswordView }],
    })
    await router.push('/reset-password?token=fixture')
    const request = vi.fn().mockResolvedValue(
      new Response(
        JSON.stringify({
          code: 'PASSWORD_TOO_COMMON',
          message: 'Gunakan kata sandi yang lebih unik.',
        }),
        { status: 400, headers: { 'Content-Type': 'application/json' } },
      ),
    )
    vi.stubGlobal('fetch', request)
    const wrapper = mount(reset ? ResetPasswordView : ChangePasswordSection, {
      global: { plugins: [router] },
    })
    try {
      await flushPromises()
      if (!reset)
        await wrapper
          .get('input[name="currentPassword"]')
          .setValue('Old password')
      const input = wrapper.get(
        `input[name="${reset ? 'password' : 'newPassword'}"]`,
      )
      const confirm = wrapper.get('input[name="confirmPassword"]')
      for (const [password, label] of [
        ['é'.repeat(11), 'Terlalu pendek'],
        ['x'.repeat(12), 'Cukup'],
        ['x'.repeat(15), 'Cukup'],
        ['x'.repeat(16), 'Kuat'],
      ] as const) {
        await input.setValue(password)
        expect(wrapper.text()).toContain(label)
      }
      await input.setValue('🐎'.repeat(11))
      await wrapper.get('form').trigger('submit')
      await flushPromises()
      expect(wrapper.text()).toContain('Kata sandi baru minimal 12 karakter.')
      expect(request).not.toHaveBeenCalled()
      await input.setValue('password1234')
      await confirm.setValue('password1234')
      await wrapper.get('form').trigger('submit')
      await vi.waitFor(() =>
        expect(wrapper.get('[role="alert"]').text()).toBe(
          'Gunakan kata sandi yang lebih unik.',
        ),
      )
      expect(request).toHaveBeenCalledTimes(1)
      await input.setValue('password changed')
      expect(wrapper.text()).not.toContain(
        'Gunakan kata sandi yang lebih unik.',
      )
    } finally {
      wrapper.unmount()
      vi.unstubAllGlobals()
    }
  })
}
