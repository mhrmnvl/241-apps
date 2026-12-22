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
import { portalMenuSections } from './menuConfig'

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

describe('portal app shell', () => {
  it('uses the portal admin menu', () => {
    expect(appShell.menuSections).toBe(portalMenuSections)
  })

  it('shows an admin the pages they may open', async () => {
    const reader = await mountShell(['portal-posts.read'])
    expect(reader.find('a[href="/admin/news"]').exists()).toBe(true)
    const nobody = await mountShell()
    expect(nobody.find('a[href="/admin/news"]').exists()).toBe(false)
  })
})
