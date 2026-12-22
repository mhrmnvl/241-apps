// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import type { App } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { AppShellLayout } from '@mts241alikhlash/platform/layout/shell'
import { appShell } from './appShell'

async function mountShell(permissions: string[] = []) {
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'u1',
    username: 'u',
    isActive: true,
    roles: [],
    permissions,
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const wrapper = mount(AppShellLayout, {
    global: {
      plugins: [
        pinia,
        router,
        { install: (app: App) => provideAppShell(app, appShell) },
      ],
      stubs: { HeaderAppSwitcher: true },
    },
  })
  await flushPromises()
  return wrapper
}

describe('admission app shell', () => {
  it('hides the applicant menu from admission staff', async () => {
    const wrapper = await mountShell(['admissions.read', 'admissions.apply'])
    expect(wrapper.text()).not.toContain('Status Pendaftaran')
  })

  it('shows the applicant menu to applicants', async () => {
    const wrapper = await mountShell(['admissions.apply'])
    expect(wrapper.text()).toContain('Status Pendaftaran')
  })
})
