// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { googleSignIn } from '../services/googleSignIn'
import LoginForm from './LoginForm.vue'

it('connects the password label and validation state to the textbox', async () => {
  const wrapper = mount(LoginForm, {
    global: {
      plugins: [
        createPinia(),
        createRouter({ history: createMemoryHistory(), routes: [] }),
      ],
    },
  })
  const input = wrapper.get('input[name="password"]')
  expect(input.attributes('id')).toBeTruthy()
  expect(wrapper.find(`label[for="${input.attributes('id')}"]`).exists()).toBe(
    true,
  )
  expect(input.attributes('aria-describedby')).toBeTruthy()
  await wrapper.get('form').trigger('submit')
  await vi.waitFor(() => expect(input.attributes('aria-invalid')).toBe('true'))
  wrapper.unmount()
})

it('hands the requested page to the Google sign-in', async () => {
  const start = vi.spyOn(googleSignIn, 'start').mockReturnValue(undefined)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/login', component: LoginForm }],
  })
  await router.push('/login?redirect=/registration/form')
  const wrapper = mount(LoginForm, {
    global: { plugins: [createPinia(), router] },
  })

  const button = wrapper
    .findAll('button')
    .find((node) => node.text() === 'Lanjutkan dengan Google')
  await button!.trigger('click')

  expect(start).toHaveBeenCalledExactlyOnceWith({
    redirect: '/registration/form',
  })
  wrapper.unmount()
})

it('leaves Google out when asked to', () => {
  const wrapper = mount(LoginForm, {
    props: { google: false },
    global: {
      plugins: [
        createPinia(),
        createRouter({ history: createMemoryHistory(), routes: [] }),
      ],
    },
  })
  expect(wrapper.text()).not.toContain('Google')
  expect(wrapper.findAll('span').some((node) => node.text() === 'atau')).toBe(
    false,
  )
  wrapper.unmount()
})

it('accepts a username or email and submits only login and password', async () => {
  const submit = vi.fn().mockResolvedValue(undefined)
  const wrapper = mount(LoginForm, {
    props: { submit },
    global: {
      plugins: [
        createPinia(),
        createRouter({ history: createMemoryHistory(), routes: [] }),
      ],
    },
  })
  const input = wrapper.get('input[name="login"]')
  expect(
    wrapper.get(`label[for="${input.attributes('id')}"]`).text(),
  ).toContain('Username atau email')
  expect(input.attributes('autocapitalize')).toBe('none')
  expect(input.attributes('autocomplete')).toBe('username')
  expect(input.attributes('spellcheck')).toBe('false')
  await input.setValue('  Guru@Example.org  ')
  await wrapper.get('input[name="password"]').setValue('  keep spaces  ')
  await wrapper.get('form').trigger('submit')
  await vi.waitFor(() =>
    expect(submit).toHaveBeenCalledWith({
      login: 'Guru@Example.org',
      password: '  keep spaces  ',
    }),
  )
  wrapper.unmount()
})

it('shows why the sign-in was refused in the label of the password', async () => {
  const refusal = 'Username atau kata sandi salah.'
  const wrapper = mount(LoginForm, {
    props: { submit: vi.fn().mockRejectedValue(new Error(refusal)) },
    global: {
      plugins: [
        createPinia(),
        createRouter({ history: createMemoryHistory(), routes: [] }),
      ],
    },
  })
  const password = wrapper.get('input[name="password"]')
  const label = wrapper.get(`label[for="${password.attributes('id')}"]`)
  await wrapper.get('input[name="login"]').setValue('guru')
  await password.setValue('salah')
  await wrapper.get('form').trigger('submit')

  await vi.waitFor(() => expect(label.text()).toBe(refusal))
  await password.trigger('blur')
  expect(label.text()).toBe(refusal)

  await password.setValue('benar')
  await vi.waitFor(() => expect(label.text()).toBe('Kata sandi'))
  wrapper.unmount()
})
