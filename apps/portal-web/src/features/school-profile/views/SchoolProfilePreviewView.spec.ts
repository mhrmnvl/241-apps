// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { buttonNamed } from '@/test/buttonNamed'
import { makeTestUser } from '@/test/fixtures'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { homepageApi } from '@/features/homepage/api/homepageApi'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { SAMPLE_TIMETABLE } from '@/test/academicParts'
import { SAMPLE_ADMISSION, SAMPLE_TITLES } from '@/test/servedParts'
import { landingApi } from '@/features/landing/api/landingApi'
import { pageApi } from '@/features/page/api/pageApi'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import SchoolProfilePreviewView from './SchoolProfilePreviewView.vue'

describe('SchoolProfilePreviewView', () => {
  const createObjectURL = vi.fn((_blob: Blob) => 'blob:preview-slide')
  const revokeObjectURL = vi.fn()

  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(landingApi, 'getAdmission').mockResolvedValue(SAMPLE_ADMISSION)
    vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue(SAMPLE_TITLES)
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

  it('preloads draft slide and principal blobs, shows the draft on every page, and skips public profile fetch', async () => {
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
    const downloadFileId = '33333333-3333-4333-8333-333333333333'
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
      structure: {
        roles: [{ id: 'r1', name: 'Mudir', duty: 'Memimpin.', level: 1 }],
        needs: [],
      },
      milestones: [{ year: '1999', title: 'Dibuka draf', text: 'Awalnya.' }],
      dayActivities: [{ startTime: '07:00', title: 'Apel draf', text: '-' }],
      letters: [{ name: 'Surat draf', needs: ['Foto'] }],
      visit: { days: [1], times: ['10:45'], maxPeople: 5 },
      downloads: [
        { title: 'Tata tertib', description: '', fileId: downloadFileId },
      ],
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
        academic: {
          classroomCount: 0,
          classrooms: [],
          curricula: [],
          extracurriculars: [],
          grades: [],
          subjectCount: 0,
          timetable: SAMPLE_TIMETABLE,
        },
        employee: null,
        student: null,
        syncedAt: '2026-12-12T00:00:00Z',
      },
    })

    vi.spyOn(landingApi, 'getEmployeeMessages').mockResolvedValue([])
    vi.spyOn(landingApi, 'getStories').mockRejectedValue(new Error('down'))
    vi.spyOn(landingApi, 'getWorks').mockRejectedValue(new Error('down'))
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
    expect(fetchBlobSpy).not.toHaveBeenCalledWith(downloadFileId)

    const open = async (name: string) => {
      const choices = wrapper.get('[aria-label="Halaman pratinjau"]')
      await buttonNamed(choices, name).trigger('click')
      await flushPromises()
      expect(choices.get('[aria-pressed="true"]').text()).toBe(name)
      expect(wrapper.get('h1').text()).toBe(name)
    }
    await open('Profil')
    expect(router.currentRoute.value.query).toEqual({ page: 'about' })
    expect(wrapper.get('#profil').text()).toContain('Isi sambutan draf.')
    expect(wrapper.get('#profil img').attributes('src')).toBe(
      'blob:preview-slide',
    )
    expect(wrapper.get('#struktur').text()).toContain('Mudir')
    expect(wrapper.get('#perjalanan').text()).toContain('Dibuka draf')
    await open('Siswa')
    expect(wrapper.find('#jadwal').exists()).toBe(true)
    await open('Kegiatan')
    expect(wrapper.get('#foto img').attributes('src')).toBe(
      'blob:preview-slide',
    )
    expect(wrapper.get('#sehari').text()).toContain('Apel draf')
    await open('Layanan')
    expect(wrapper.get('#surat').text()).toContain('Surat draf')
    expect(fetchBlobSpy).toHaveBeenCalledWith(downloadFileId)
    expect(wrapper.get('.downloads a').attributes('href')).toBe(
      'blob:preview-slide',
    )
    await open('Info PPDB')
    expect(wrapper.get('#kunjungan').text()).toContain('10.45')
    expect(wrapper.find('#ppdb').exists()).toBe(true)
    expect(publicProfileSpy).not.toHaveBeenCalled()

    wrapper.unmount()
  })
})
