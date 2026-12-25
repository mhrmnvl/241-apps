// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { ServiceRequestError } from '@/shared/api/clients'
import { makeTestUser } from '@/__tests__/fixtures'
import type { AdminSchoolProfile } from '../types'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import SchoolProfileSettingsView from './SchoolProfileSettingsView.vue'

function makeAdminProfile(
  overrides: Partial<AdminSchoolProfile> = {},
): AdminSchoolProfile {
  const defaults = {
    hero: {
      headline: 'Judul Bawaan',
      description: 'Deskripsi bawaan madrasah.',
      primaryCtaLabel: 'Daftar Santri Baru',
      primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
      slides: [
        {
          fileId: null,
          builtInSrc: '/hero/baiat.webp',
          title: 'Baiat Santri',
          caption: 'Upacara santri.',
          alt: 'Santri baiat',
        },
      ],
    },
    about: {
      principalGreetingTitle: 'Sambutan Kepala Madrasah',
      principalGreetingBody: 'Assalamualaikum warahmatullahi wabarakatuh.',
      principalPhotoFileId: null,
      history: 'Sejarah madrasah.',
      vision: 'Visi madrasah.',
      missions: ['Misi pertama'],
      accreditation: {
        grade: 'A',
        certificateNumber: 'SK-241',
        year: 2024,
      },
      serviceHours: 'Senin - Sabtu 07.00 - 15.00 WIB',
    },
    highlights: [{ title: 'Tahfidz', description: 'Program tahfidz.' }],
    gravityPills: ['Kurikulum Merdeka'],
  }

  return {
    defaults,
    draft: null,
    published: defaults,
    hasUnpublishedChanges: true,
    publishedAt: '2026-12-10T01:00:00Z',
    draftUpdatedAt: '2026-12-11T01:00:00Z',
    liveSnapshot: {
      identity: { name: 'MTs Persis 241 Al-Ikhlash', status: 'PRIVATE' },
      academic: null,
      employee: null,
      student: null,
      syncedAt: '2026-12-12T00:00:00Z',
    },
    ...overrides,
  }
}

const RouterHost = defineComponent({
  setup() {
    return () => h(RouterView)
  },
})

async function mountSettingsView(permissions: string[]) {
  setActivePinia(createPinia())
  useAuthStore().setUser(makeTestUser(permissions))

  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      {
        path: '/admin/profile',
        name: 'admin-school-profile',
        component: SchoolProfileSettingsView,
      },
      {
        path: '/admin/profile/preview',
        name: 'admin-school-profile-preview',
        component: { template: '<div>Preview</div>' },
      },
    ],
  })
  await router.push('/admin/profile')
  await router.isReady()

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })

  const wrapper = mount(RouterHost, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
    },
  })
  await flushPromises()
  return { wrapper, router }
}

describe('SchoolProfileSettingsView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('saves draft, guards dirty navigation, handles 409 publish conflict, discards, and validates nested arrays', async () => {
    const initial = makeAdminProfile()
    const getSpy = vi
      .spyOn(schoolProfileAdminApi, 'getProfile')
      .mockResolvedValue(initial)
    const saveSpy = vi
      .spyOn(schoolProfileAdminApi, 'saveDraft')
      .mockResolvedValue({ ...initial, hasUnpublishedChanges: true })
    const publishSpy = vi
      .spyOn(schoolProfileAdminApi, 'publish')
      .mockRejectedValueOnce(
        new ServiceRequestError(409, { message: 'Konflik versi' }, 'CONFLICT'),
      )
    const discardSpy = vi
      .spyOn(schoolProfileAdminApi, 'discard')
      .mockResolvedValue({ ...initial, hasUnpublishedChanges: false })

    const { wrapper, router } = await mountSettingsView([
      'portal-settings.read',
      'portal-settings.update',
    ])

    expect(wrapper.text()).toContain('Ada perubahan belum diterbitkan')
    expect(wrapper.text()).not.toContain('Pilih dari Pustaka Media')

    const headlineInput = wrapper.get('input[name="hero.headline"]')
    await headlineInput.setValue('Judul Diperbarui')
    await flushPromises()

    void router.push('/admin/profile/preview')
    await flushPromises()
    const leaveDialog = document.body.querySelector('[role="alertdialog"]')
    expect(leaveDialog?.textContent).toContain('Tinggalkan halaman ini?')
    leaveDialog?.querySelector('button')?.click()
    await flushPromises()
    expect(router.currentRoute.value.path).toBe('/admin/profile')

    const publishButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Terbitkan')
    expect(publishButton?.attributes('disabled')).toBeDefined()

    const saveButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan draf')
    await saveButton?.trigger('click')
    await flushPromises()
    expect(saveSpy).toHaveBeenCalledTimes(1)
    expect(saveSpy.mock.calls[0][0].hero.headline).toBe('Judul Diperbarui')

    const publishAfterSave = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Terbitkan')
    expect(publishAfterSave?.attributes('disabled')).toBeUndefined()
    await publishAfterSave?.trigger('click')
    await flushPromises()

    const confirmPublish = document.body.querySelector(
      '[data-test="confirm-profile-action"]',
    )
    confirmPublish?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
    expect(publishSpy).toHaveBeenCalledTimes(1)
    expect(getSpy.mock.calls.length).toBeGreaterThanOrEqual(2)

    const discardButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Buang perubahan')
    await discardButton?.trigger('click')
    await flushPromises()
    const confirmDiscard = document.body.querySelector(
      '[data-test="confirm-profile-action"]',
    )
    confirmDiscard?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
    expect(discardSpy).toHaveBeenCalledTimes(1)

    const addMissionBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Tambah misi'))
    await addMissionBtn?.trigger('click')
    await flushPromises()
    await saveButton?.trigger('click')
    await flushPromises()
    expect(saveSpy).toHaveBeenCalledTimes(1)

    const fillBuiltInBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Isi dengan bawaan')
    await fillBuiltInBtn?.trigger('click')
    await flushPromises()
    expect(
      (wrapper.get('input[name="hero.headline"]').element as HTMLInputElement)
        .value,
    ).toBe('Judul Bawaan')

    wrapper.unmount()
  })

  it('disables write actions without portal-settings.update and shows library picker with portal-posts.read', async () => {
    vi.spyOn(schoolProfileAdminApi, 'getProfile').mockResolvedValue(
      makeAdminProfile(),
    )

    const { wrapper } = await mountSettingsView([
      'portal-settings.read',
      'portal-posts.read',
    ])

    expect(wrapper.text()).toContain('Pilih dari Pustaka Media')
    const saveButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan draf')
    expect(saveButton?.attributes('disabled')).toBeDefined()

    wrapper.unmount()
  })
})
