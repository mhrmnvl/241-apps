// @vitest-environment happy-dom
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import { LANDING_DEFAULTS } from '../../landing/data/landingDefaults'
import * as landingAdminApi from '../api/landingAdminApi'
import LandingSettingsView from './LandingSettingsView.vue'

async function mountWithPermissions(permissions: string[]) {
  const { plugins, router } = createTestPlugins({
    routes: [
      {
        path: '/admin/landing',
        name: 'admin-landing',
        component: LandingSettingsView,
      },
      {
        path: '/admin/landing/preview',
        name: 'admin-landing-preview',
        component: { template: '<div />' },
      },
    ],
  })
  if (router) {
    await router.push('/admin/landing')
    await router.isReady()
  }
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'admin-1',
    identifier: 'admin@example.com',
    isActive: true,
    name: 'Admin PSB',
    roles: [],
    permissions,
  })
  return mount(LandingSettingsView, { global: { plugins } })
}

describe('LandingSettingsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(landingAdminApi, 'getLandingDraft').mockResolvedValue({
      sections: {
        hero: LANDING_DEFAULTS.hero,
        life: null,
        info: null,
        steps: null,
        faq: null,
        stories: null,
        closing: null,
      },
      hasUnpublishedChanges: true,
      publishedAt: null,
    })
  })

  it('hides update and publish actions when user only holds admission-landing.read', async () => {
    const wrapper = await mountWithPermissions(['admission-landing.read'])
    await flushPromises()

    expect(wrapper.text()).toContain('Ada perubahan belum diterbitkan')
    expect(wrapper.text()).not.toContain('Buang perubahan')
    expect(wrapper.text()).not.toContain('Terbitkan')
    expect(wrapper.text()).not.toContain('Simpan draf')
    wrapper.unmount()
  }, 15_000)

  it('shows update controls for admission-landing.update without publish button', async () => {
    const wrapper = await mountWithPermissions([
      'admission-landing.read',
      'admission-landing.update',
    ])
    await flushPromises()
    expect(wrapper.text()).toContain('Buang perubahan')
    expect(wrapper.text()).toContain('Simpan draf')
    expect(wrapper.text()).not.toContain('Terbitkan')
    wrapper.unmount()
  }, 15_000)

  it('shows publish button when user holds admission-landing.publish', async () => {
    const wrapper = await mountWithPermissions([
      'admission-landing.read',
      'admission-landing.update',
      'admission-landing.publish',
    ])
    await flushPromises()
    expect(wrapper.text()).toContain('Terbitkan')
    wrapper.unmount()
  }, 15_000)
})
