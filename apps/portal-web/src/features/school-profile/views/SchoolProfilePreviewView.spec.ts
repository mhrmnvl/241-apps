// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { makeTestUser } from '@/test/fixtures'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { homepageApi } from '@/features/homepage/api/homepageApi'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { landingApi } from '@/features/landing/api/landingApi'
import { pageApi } from '@/features/page/api/pageApi'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import SchoolProfilePreviewView from './SchoolProfilePreviewView.vue'

describe('SchoolProfilePreviewView', () => {
  const createObjectURL = vi.fn((_blob: Blob) => 'blob:preview-slide')
  const revokeObjectURL = vi.fn()

  beforeEach(() => {
    vi.restoreAllMocks()
    setActivePinia(createPinia())
    useAuthStore().setUser(
      makeTestUser(['portal-settings.read', 'portal-settings.update']),
    )
    vi.stubGlobal(
      'URL',
      Object.assign(class extends URL {}, { createObjectURL, revokeObjectURL }),
    )
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('preloads draft slide and principal blobs, renders HomeView in draft mode, and skips public profile fetch', async () => {
    const publicProfileSpy = vi.spyOn(landingApi, 'getSchoolProfile')
    vi.spyOn(homepageApi, 'getPublic').mockResolvedValue({ sections: [] })
    vi.spyOn(pageApi, 'listPublicNavigation').mockResolvedValue([])
    vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
      data: [],
      meta: { page: 1, limit: 20, total: 0 },
    })
    const fetchBlobSpy = vi
      .spyOn(schoolProfileAdminApi, 'fetchMediaBlob')
      .mockResolvedValue(new Blob(['webp'], { type: 'image/webp' }))

    const slideFileId = '11111111-1111-4111-8111-111111111111'
    const principalFileId = '22222222-2222-4222-8222-222222222222'
    const draftEditorial = {
      hero: {
        headline: 'Pratinjau Draf Hero',
        description: 'Deskripsi pratinjau draf.',
        primaryCtaLabel: 'Daftar PPDB',
        primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
        slides: [
          {
            fileId: slideFileId,
            builtInSrc: null,
            title: 'Slide Draf',
            caption: 'Caption draf.',
            alt: 'Alt draf',
          },
        ],
      },
      about: {
        principalGreetingTitle: 'Sambutan Draf',
        principalGreetingBody: 'Isi sambutan draf.',
        principalPhotoFileId: principalFileId,
        history: null,
        vision: null,
        missions: [],
        accreditation: null,
        serviceHours: null,
      },
      highlights: [],
      gravityPills: ['Tahfidz'],
    }

    vi.spyOn(schoolProfileAdminApi, 'getProfile').mockResolvedValue({
      defaults: draftEditorial,
      draft: draftEditorial,
      published: null,
      hasUnpublishedChanges: true,
      publishedAt: null,
      draftUpdatedAt: '2026-12-12T00:00:00Z',
      liveSnapshot: {
        identity: { name: 'MTs Persis 241 Al-Ikhlash' },
        academic: null,
        employee: null,
        student: null,
        syncedAt: '2026-12-12T00:00:00Z',
      },
    })

    vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/admin/profile/preview',
          name: 'admin-school-profile-preview',
          component: SchoolProfilePreviewView,
        },
        {
          path: '/admin/profile',
          name: 'admin-school-profile',
          component: { template: '<div>Settings</div>' },
        },
      ],
    })
    await router.push('/admin/profile/preview')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(SchoolProfilePreviewView, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
        stubs: { RouterLink: RouterLinkStub },
      },
    })
    await flushPromises()

    expect(publicProfileSpy).not.toHaveBeenCalled()
    expect(fetchBlobSpy).toHaveBeenCalledWith(slideFileId)
    expect(fetchBlobSpy).toHaveBeenCalledWith(principalFileId)
    expect(wrapper.get('[data-test="preview-banner"]').text()).toContain(
      'Pratinjau draf: belum terbit',
    )
    expect(wrapper.text()).toContain('Pratinjau Draf Hero')

    wrapper.unmount()
  })
})
