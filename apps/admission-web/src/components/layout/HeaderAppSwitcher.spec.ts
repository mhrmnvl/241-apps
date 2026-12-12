// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import HeaderAppSwitcher from './HeaderAppSwitcher.vue'

const { apps, load } = vi.hoisted(() => ({
  apps: { value: [] as { key: string; label: string; url: string }[] },
  load: vi.fn().mockResolvedValue(undefined),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  authConfig: ref({ ssoApp: 'admission' }),
  useSsoApps: () => ({ apps: ref(apps.value), load }),
}))

const passthrough = { template: '<div><slot /></div>' }

function mountSwitcher() {
  return mount(HeaderAppSwitcher, {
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
  it('shows current app with logo and fallback name when app list is empty', async () => {
    apps.value = []
    const wrapper = mountSwitcher()
    await flushPromises()
    expect(load).toHaveBeenCalled()
    expect(wrapper.get('img').attributes('src')).toBe('/logo.webp')
    expect(wrapper.text()).toContain('PSB MTs Persis 241')
    wrapper.unmount()
  })

  it('uses labels from SSO apps and navigates when choosing another app', async () => {
    apps.value = [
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

    const academicBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Akademik'))
    expect(academicBtn).toBeDefined()
    await academicBtn?.trigger('click')
    expect(assign).toHaveBeenCalledWith('http://academic.test')

    assign.mockClear()
    const currentBtns = wrapper
      .findAll('button')
      .filter((b) => b.text() === 'Penerimaan Santri Baru')
    for (const button of currentBtns) await button.trigger('click')
    expect(assign).not.toHaveBeenCalled()

    vi.unstubAllGlobals()
    wrapper.unmount()
  })
})
