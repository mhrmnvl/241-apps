// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { computed, ref, shallowRef } from 'vue'
import type { App } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { provideAppShell } from '@mts241alikhlash/platform/layout'
import { AppShellLayout } from '@mts241alikhlash/platform/layout/shell'
import { appShell } from './appShell'

const homeroom = shallowRef<{ title: string; url: string; icon: object }>()
const teaching = ref(null)

vi.mock('@/features/assessment/teaching', () => ({
  useTeachingSidebarMenu: () => ({ teachingSection: teaching }),
}))
vi.mock(
  '@/features/assessment/homeroom/composables/useHomeroomSidebarMenu',
  () => ({
    useHomeroomSidebarMenu: () => ({
      homeroomMenuItem: computed(() => homeroom.value ?? null),
    }),
  }),
)
vi.mock(
  '@/features/assessment/cocurricular/composables/useCocurricularSidebarMenu',
  () => ({
    useCocurricularSidebarMenu: () => ({ cocurricularMenuItem: ref(null) }),
  }),
)
vi.mock(
  '@/features/assessment/extracurricular/composables/useExtracurricularSidebarMenu',
  () => ({
    useExtracurricularSidebarMenu: () => ({
      extracurricularMenuItem: ref(null),
    }),
  }),
)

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

describe('assessment app shell', () => {
  it('adds the additional duties menu when it arrives', async () => {
    const wrapper = await mountShell()
    expect(wrapper.text()).not.toContain('Tugas Tambahan')
    homeroom.value = { title: 'Wali Kelas 7A', url: '/homeroom', icon: {} }
    await flushPromises()
    expect(wrapper.text()).toContain('Tugas Tambahan')
    expect(wrapper.text()).toContain('Wali Kelas 7A')
  })
})
