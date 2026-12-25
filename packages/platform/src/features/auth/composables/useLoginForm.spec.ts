// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { authConfig, configureAuth } from '../config'
import { useLoginForm } from './useLoginForm'

const push = vi.fn()
const loginUser = vi.fn<(...args: unknown[]) => unknown>()

vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))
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
    loginUser.mockReset().mockResolvedValue(undefined)
  })

  it('goes to the configured home route after login', async () => {
    configureAuth({ homeRoute: '/beranda' })
    const api = submit()
    await api.onSubmit()
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/beranda')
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

  it('shows the message a custom sign-in fails with', async () => {
    const api = submit(
      vi
        .fn()
        .mockRejectedValue(new Error('Nama pengguna atau kata sandi salah.')),
    )
    await api.onSubmit()
    await flushPromises()
    expect(api.errorMessage.value).toBe('Nama pengguna atau kata sandi salah.')
  })
})
