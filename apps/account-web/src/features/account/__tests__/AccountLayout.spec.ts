// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { ref } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const logoutMock = vi.fn().mockResolvedValue(undefined)
const appsRef = ref([
  { key: 'library', label: 'Perpustakaan', url: 'http://localhost:5185' },
])
const loadMock = vi.fn().mockResolvedValue(undefined)

vi.mock('@mts241alikhlash/platform/auth', () => ({
  authService: { logoutUser: () => logoutMock() },
  useAuthStore: () => ({
    user: { id: 'u1', identifier: 'ustadz.ahmad', name: 'Ahmad Fauzi' },
  }),
  useSsoApps: () => ({
    apps: appsRef,
    load: () => loadMock(),
  }),
}))

vi.mock('@mts241alikhlash/platform/profile', () => ({
  ChangePasswordSection: {
    name: 'ChangePasswordSection',
    template: '<div data-test="change-password-section" />',
  },
}))

vi.mock('@mts241alikhlash/ui', () => ({
  NavUser: {
    name: 'NavUser',
    props: ['compact', 'user'],
    emits: ['view-profile', 'change-password', 'logout'],
    template: `
      <div>
        <button data-test="nav-profile" @click="$emit('view-profile')">Profil</button>
        <button data-test="nav-password" @click="$emit('change-password')">Password</button>
        <button data-test="nav-logout" @click="$emit('logout')">Keluar</button>
      </div>
    `,
  },
}))

vi.mock('@mts241alikhlash/ui/sidebar', () => ({
  SidebarProvider: {
    name: 'SidebarProvider',
    template: '<div><slot /></div>',
  },
}))

vi.mock('@mts241alikhlash/ui/tooltip', () => ({
  TooltipProvider: {
    name: 'TooltipProvider',
    template: '<div><slot /></div>',
  },
}))

vi.mock('@mts241alikhlash/ui/dialog', () => ({
  Dialog: {
    name: 'Dialog',
    props: ['open'],
    template: '<div v-if="open" data-test="password-dialog"><slot /></div>',
  },
  DialogContent: { template: '<div><slot /></div>' },
  DialogDescription: { template: '<p><slot /></p>' },
  DialogHeader: { template: '<div><slot /></div>' },
  DialogTitle: { template: '<h2><slot /></h2>' },
}))

import AccountLayout from '@/layouts/AccountLayout.vue'

describe('AccountLayout', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
  })

  it('renders brand link, contextual back link from ?from=, and NavUser actions', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', name: 'launcher', component: { template: '<div />' } },
        {
          path: '/profile',
          name: 'profile-view',
          component: { template: '<div />' },
        },
      ],
    })
    await router.push('/?from=library')
    await router.isReady()

    const assignMock = vi.fn()
    vi.spyOn(window, 'location', 'get').mockReturnValue({
      ...window.location,
      assign: assignMock,
    })

    const wrapper = mount(AccountLayout, {
      global: { plugins: [router] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('241 Apps')
    const backLink = wrapper.find('a[href="http://localhost:5185"]')
    expect(backLink.exists()).toBe(true)
    expect(backLink.text()).toContain('Kembali ke Perpustakaan')

    await wrapper.find('[data-test="nav-password"]').trigger('click')
    expect(wrapper.find('[data-test="password-dialog"]').exists()).toBe(true)
    expect(wrapper.find('[data-test="change-password-section"]').exists()).toBe(
      true,
    )

    await wrapper.find('[data-test="nav-profile"]').trigger('click')
    await flushPromises()
    expect(router.currentRoute.value.name).toBe('profile-view')

    await wrapper.find('[data-test="nav-logout"]').trigger('click')
    await flushPromises()
    expect(logoutMock).toHaveBeenCalledOnce()
    expect(assignMock).toHaveBeenCalledWith('/login')
  })
})
