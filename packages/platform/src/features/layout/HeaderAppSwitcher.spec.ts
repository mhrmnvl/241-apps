// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { configureAuth } from '../auth'
import HeaderAppSwitcher from './HeaderAppSwitcher.vue'

const { sso } = vi.hoisted(() => ({
  sso: { list: [] as { key: string; label: string; url: string }[] },
}))

vi.mock('../auth/composables/useSsoApps', () => ({
  useSsoApps: () => ({
    apps: { value: sso.list },
    load: vi.fn().mockResolvedValue(undefined),
  }),
}))

const passthrough = { template: '<div><slot /></div>' }

function mountSwitcher() {
  return mount(HeaderAppSwitcher, {
    props: { name: 'PSB MTs Persis 241' },
    global: {
      stubs: {
        DropdownMenu: passthrough,
        DropdownMenuContent: passthrough,
        DropdownMenuTrigger: passthrough,
        DropdownMenuItem: { template: '<button><slot /></button>' },
      },
    },
  })
}

describe('HeaderAppSwitcher', () => {
  beforeEach(() => {
    configureAuth({ ssoApp: 'admission' })
  })

  it('uses SSO labels and navigates only when choosing another app', async () => {
    sso.list = [
      {
        key: 'admission',
        label: 'Penerimaan Santri Baru',
        url: 'http://admission.test',
      },
      { key: 'academic', label: 'Akademik', url: 'http://academic.test' },
    ]
    const assign = vi.fn()
    vi.stubGlobal('location', { ...window.location, assign })
    const wrapper = mountSwitcher()
    await flushPromises()

    const buttons = wrapper.findAll('button')
    await buttons
      .find((button) => button.text().includes('Akademik'))
      ?.trigger('click')
    expect(assign).toHaveBeenCalledWith('http://academic.test')

    assign.mockClear()
    for (const button of buttons.filter(
      (candidate) => candidate.text() === 'Penerimaan Santri Baru',
    ))
      await button.trigger('click')
    expect(assign).not.toHaveBeenCalled()

    vi.unstubAllGlobals()
    wrapper.unmount()
  })
})
