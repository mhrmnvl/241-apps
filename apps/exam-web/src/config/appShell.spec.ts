// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { computed, ref } from 'vue'
import type { App } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { AppShellLayout } from '@mts241alikhlash/platform/layout/shell'
import { appShell } from './appShell'

const title = ref('Paket A')

vi.mock('@/features/exam-package/composables/usePackageSidebarMenu', () => ({
  usePackageSidebarMenu: () => ({
    resolvedMenuSections: computed(() => [
      {
        key: 'packages',
        label: 'Paket',
        items: [{ title: title.value, url: '/a', icon: {} }],
      },
    ]),
  }),
}))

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

describe('exam app shell', () => {
  it('updates the sidebar when the package menu changes', async () => {
    const wrapper = await mountShell()
    expect(wrapper.text()).toContain('Paket A')
    title.value = 'Paket B'
    await flushPromises()
    expect(wrapper.text()).toContain('Paket B')
    expect(wrapper.text()).not.toContain('Paket A')
  })
})
