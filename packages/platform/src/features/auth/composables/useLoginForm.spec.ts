// @vitest-environment happy-dom
import {
  SERVICE_FAULT_MESSAGE,
  serviceUnavailableMessage,
} from '@mts241alikhlash/web-shared/utils/service-error'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { authConfig, configureAuth } from '../config'
import { useLoginForm } from './useLoginForm'

const push = vi.fn()
const route = { query: {} as Record<string, string> }
const loginUser = vi.fn<(...args: unknown[]) => unknown>()

vi.mock('vue-router', () => ({
  useRoute: () => route,
  useRouter: () => ({ push }),
}))
vi.mock('../services/authService', () => ({
  authService: { loginUser: (...args: unknown[]) => loginUser(...args) },
}))

function submit(custom?: Parameters<typeof useLoginForm>[0]) {
  let api!: ReturnType<typeof useLoginForm>
  mount(
    defineComponent({
      setup() {
        api = useLoginForm(custom)
        return () => null
      },
    }),
  )
  api.form.setValues({ login: 'admin', password: 'secret' })
  return api
}

describe('useLoginForm', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    push.mockReset()
    route.query = {}
    loginUser.mockReset().mockResolvedValue(undefined)
  })

  it('goes to the configured home route after login', async () => {
    configureAuth({ homeRoute: '/beranda' })
    const api = submit()
    await api.onSubmit()
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/beranda')
  })

  it('goes to the page that asked for the login', async () => {
    route.query = { redirect: '/registration?step=2' }
    const api = submit()
    await api.onSubmit()
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/registration?step=2')
  })

  it('goes to / with the default config', async () => {
    authConfig.value.homeRoute = '/'
    const api = submit()
    await api.onSubmit()
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/')
  })

  it('hands the trimmed credentials to a custom sign-in instead of the app login', async () => {
    const custom = vi.fn().mockResolvedValue(undefined)
    const api = submit(custom)
    api.form.setValues({ login: ' admin ', password: 'secret' })
    await api.onSubmit()
    await flushPromises()
    expect(custom).toHaveBeenCalledWith({
      login: 'admin',
      password: 'secret',
    })
    expect(loginUser).not.toHaveBeenCalled()
    expect(push).not.toHaveBeenCalled()
  })

  it('puts a refusal at the password', async () => {
    const api = submit(
      vi.fn().mockRejectedValue(new Error('Username atau kata sandi salah.')),
    )
    await api.onSubmit()
    await flushPromises()
    expect(api.form.errors.value.password).toBe(
      'Username atau kata sandi salah.',
    )
    expect(api.errorMessage.value).toBeNull()
  })

  it.each([
    serviceUnavailableMessage(new Error('Network Error')),
    SERVICE_FAULT_MESSAGE,
  ])('does not blame the password for "%s"', async (message) => {
    const api = submit(vi.fn().mockRejectedValue(new Error(message)))
    await api.onSubmit()
    await flushPromises()
    expect(api.errorMessage.value).toBe(message)
    expect(api.form.errors.value.password).toBeUndefined()
  })
})
