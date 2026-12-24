// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { ref } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { describe, expect, it, vi } from 'vitest'
import { createPinia } from 'pinia'
import AppLayout from './AppLayout.vue'

const { changePassword, legacyChangePassword } = vi.hoisted(() => ({
  changePassword: vi.fn().mockResolvedValue({}),
  legacyChangePassword: vi.fn(),
}))
vi.mock('../auth', () => ({
  useAuthSession: () => ({
    user: ref({ id: 'user-1', name: 'Admin', roles: ['ADMIN'] }),
    logoutUser: vi.fn(),
    changePassword: legacyChangePassword,
  }),
  authApi: { changePassword },
}))
vi.mock('vue-sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const passthrough = { template: '<div><slot /></div>' }
const router = () =>
  createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { template: '<div />' } }],
  })
function mountLayout() {
  return mount(AppLayout, {
    props: { menuSections: [] },
    slots: { 'app-switcher': '<header-app-switcher-stub />' },
    global: {
      plugins: [createPinia(), router()],
      stubs: {
        AppSidebar: true,
        RouterView: true,
        Dialog: passthrough,
        DialogContent: passthrough,
        DialogHeader: passthrough,
        DialogTitle: passthrough,
        DialogDescription: passthrough,
        DialogFooter: passthrough,
        DropdownMenu: passthrough,
        DropdownMenuContent: passthrough,
        DropdownMenuGroup: passthrough,
        DropdownMenuTrigger: passthrough,
        DropdownMenuLabel: passthrough,
        DropdownMenuSeparator: true,
        DropdownMenuItem: { template: '<button><slot /></button>' },
      },
    },
  })
}

describe('header controls', () => {
  it('exposes the inner scroll container for restoring list position', () => {
    const wrapper = mountLayout()
    expect(wrapper.find('[data-app-scroll]').exists()).toBe(true)
    wrapper.unmount()
  })

  it('names the search button and the account menu', () => {
    const wrapper = mountLayout()
    expect(wrapper.find('button[aria-label="Cari halaman"]').exists()).toBe(
      true,
    )
    const accountButton = wrapper
      .findAll('button')
      .find(
        (b) =>
          b.text().includes('Admin') && b.find('[data-slot="avatar"]').exists(),
      )
    expect(accountButton).toBeDefined()
    wrapper.unmount()
  })

  it('floats the top bar inside the content inset', () => {
    const wrapper = mountLayout()
    const inset = wrapper.get('[data-slot="sidebar-inset"]')
    const topBar = inset.get('header[data-app-topbar]')
    expect(topBar.classes()).toContain('rounded-lg')
    expect(topBar.classes()).not.toContain('fixed')
    wrapper.unmount()
  })

  it('keeps the app switcher in the top bar for small screens and gives every header control the same 32 px size', () => {
    const wrapper = mountLayout()
    const topBar = wrapper.get('header[data-app-topbar]')
    expect(topBar.find('header-app-switcher-stub').exists()).toBe(true)
    const search = topBar.get('button[aria-label="Cari halaman"]')
    expect(search.classes()).toContain('size-8')
    expect(search.classes()).not.toContain('md:size-7')
    const trigger = topBar.get('button[aria-label="Buka menu"]')
    expect(trigger.classes()).toContain('size-8')
    wrapper.unmount()
  })

  it('shows the breadcrumb in the top bar header', () => {
    const wrapper = mountLayout()
    expect(
      wrapper
        .get('header[data-app-topbar]')
        .find('[data-slot="breadcrumb"]')
        .exists(),
    ).toBe(true)
    wrapper.unmount()
  })

  it('uses the profile password-change flow, including current password and eight-character validation', async () => {
    const wrapper = mountLayout()
    await wrapper
      .findAll('button')
      .find((b) => b.text() === 'Ganti Kata Sandi')!
      .trigger('click')
    expect(wrapper.find('input[name="currentPassword"]').exists()).toBe(true)
    await wrapper.get('input[name="currentPassword"]').setValue('old-password')
    await wrapper.get('input[name="newPassword"]').setValue('short6')
    await wrapper.get('input[name="confirmPassword"]').setValue('short6')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(changePassword).not.toHaveBeenCalled()
    await wrapper.get('input[name="newPassword"]').setValue('new-password')
    await wrapper.get('input[name="confirmPassword"]').setValue('new-password')
    await wrapper.get('form').trigger('submit')
    await vi.waitFor(() =>
      expect(changePassword).toHaveBeenCalledWith({
        currentPassword: 'old-password',
        newPassword: 'new-password',
      }),
    )
    expect(legacyChangePassword).not.toHaveBeenCalled()
    wrapper.unmount()
  })
})
