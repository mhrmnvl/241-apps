// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import type { PublicSchoolProfile } from '../types'
import { landingApi } from '../api/landingApi'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import { SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { homepageApi } from '@/features/homepage/api/homepageApi'
import { pageApi } from '@/features/page/api/pageApi'
import SchoolInformationView from '@/features/homepage/views/SchoolInformationView.vue'
import HomeView from '@/features/homepage/views/HomeView.vue'
import PublicLayout from '@/layouts/PublicLayout.vue'
import {
  ABOUT_SECTIONS,
  HOME_SECTIONS,
  SERVICES_SECTIONS,
  STUDENTS_SECTIONS,
} from '../data/landingSections'
import { searchLocalProfile } from '../utils/localProfileSearch'
import LandingContactSection from './LandingContactSection.vue'
import LandingCurriculumSection from './LandingCurriculumSection.vue'
import LandingGravityStage from './LandingGravityStage.vue'
import LandingPortalFeedSection from './LandingPortalFeedSection.vue'

function makeProfile(
  overrides: Partial<PublicSchoolProfile> = {},
): PublicSchoolProfile {
  return {
    editorial: {
      hero: {
        headline:
          'Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah.',
        description:
          'MTs Persis 241 Al-Ikhlash memadukan Kurikulum Merdeka dan kepesantrenan.',
        primaryCtaLabel: 'Daftar Siswa Baru',
        primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
        slides: [
          {
            fileId: null,
            builtInSrc: '/hero/baiat.webp',
            title: "Bai'at Siswa",
            caption: 'Upacara ikrar kedisiplinan siswa.',
            alt: 'Siswa mengikuti upacara baiat',
          },
          {
            fileId: '11111111-1111-4111-8111-111111111111',
            builtInSrc: null,
            title: "Tahfidz Al-Qur'an",
            caption: 'Hafalan rutin setiap pagi.',
            alt: 'Siswa menghafal Al-Quran',
          },
        ],
      },
      about: {
        principalGreetingTitle: null,
        principalGreetingBody: null,
        principalPhotoFileId: null,
        history: null,
        vision: null,
        missions: [],
        accreditation: null,
        serviceHours: 'Senin - Sabtu 07.00 - 15.00 WIB',
      },
      highlights: [],
      gravityPills: ["Tahfidz Al-Qur'an", 'Kurikulum Merdeka', 'Bahasa Arab'],
    },
    identity: {
      name: 'MTs Persis 241 Al-Ikhlash',
      surname: '241 Al-Ikhlash',
      status: 'PRIVATE',
      typeName: 'MTs',
      nsm: '121232050045',
      npsn: '20278900',
      email: 'info@mts241alikhlash.sch.id',
      phone: '0262-123456',
      website: 'https://mts241alikhlash.sch.id',
      address: 'Jl. Raya Al-Ikhlash No. 241, Garut, Jawa Barat',
      addressParts: null,
      latitude: -7.2564,
      longitude: 107.8241,
      socialMedias: [],
    },
    academic: {
      academicYear: { name: '2026/2027' },
      curricula: ['Kurikulum Merdeka'],
      primaryCurriculumName: 'Kurikulum Merdeka',
      classroomCount: 6,
      classrooms: ['VII A', 'VII B'],
      subjectCount: 18,
      grades: [
        {
          id: 'g7',
          name: 'Kelas VII',
          level: 7,
          curriculumName: 'Kurikulum Merdeka',
          subjectGroups: [
            {
              label: 'Kelompok Umum',
              subjects: [
                { code: 'MTK', name: 'Matematika' },
                { code: 'IPA', name: 'Ilmu Pengetahuan Alam' },
              ],
            },
          ],
        },
      ],
      extracurriculars: [
        { id: 'ex1', name: 'Pramuka', description: 'Kepanduan siswa' },
        { id: 'ex2', name: 'Tahfidz Club', description: 'Hafalan Al-Quran' },
      ],
    },
    employee: {
      totalEmployees: 30,
      teacherCount: 22,
      staffCount: 8,
      leadership: [],
    },
    student: {
      activeStudentCount: 180,
      graduatedStudentCount: 450,
    },
    syncedAt: '2026-12-12T00:00:00Z',
    ...overrides,
  }
}

function makeQueryClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
}

describe('Landing sections', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
    vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({
      data: [],
      meta: { page: 1, limit: 20, total: 0 },
    })
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  function mountHome(profile: PublicSchoolProfile) {
    vi.spyOn(homepageApi, 'getPublic').mockResolvedValue({ sections: [] })
    return mount(HomeView, {
      props: { mode: 'draft', draftOverride: profile },
      global: {
        plugins: [[VueQueryPlugin, { queryClient: makeQueryClient() }]],
        stubs: { RouterLink: RouterLinkStub },
      },
    })
  }

  it('shows every photo with its caption and resolves uploaded media URLs', () => {
    const photos = mountHome(makeProfile()).findAll('.photo-collage figure')

    expect(photos.map((photo) => photo.get('img').attributes('src'))).toEqual([
      '/hero/baiat.webp',
      '/portal/public/media/11111111-1111-4111-8111-111111111111',
    ])
    expect(photos[1]?.get('img').attributes('alt')).toBe(
      'Siswa menghafal Al-Quran',
    )
    expect(photos[1]?.text()).toContain('Hafalan rutin setiap pagi.')
  })

  it('shows the built-in photo when no photo is configured', () => {
    const profile = makeProfile()
    profile.editorial.hero.slides = []

    const photos = mountHome(profile).findAll('.photo-collage figure')

    expect(photos).toHaveLength(1)
    expect(photos[0]?.get('img').attributes('src')).toBe('/hero/baiat.webp')
  })

  it('selects a photo and its caption from the thumbnail controls', async () => {
    const wrapper = mountHome(makeProfile())
    const choices = wrapper.findAll('.photo-choices button')
    expect(choices[0]?.attributes('aria-pressed')).toBe('true')
    await choices[1]?.trigger('click')
    expect(choices[0]?.attributes('aria-pressed')).toBe('false')
    expect(choices[1]?.attributes('aria-pressed')).toBe('true')
    expect(wrapper.get('.photo-item--selected').text()).toContain(
      'Hafalan rutin setiap pagi.',
    )
  })

  it('explains the three pillars below the headline', () => {
    const wrapper = mountHome(makeProfile())

    expect(wrapper.get('h1').text()).toBe(
      'Ilmu syariah, akhlak, dan sains dalam satu keseharian madrasah.',
    )
    expect(
      wrapper.findAll('.pillar h3').map((heading) => heading.text()),
    ).toEqual(['Ilmu syariah', 'Akhlak', 'Sains'])
  })

  it('renders home sections in order and links to the moved curriculum', () => {
    const wrapper = mountHome(makeProfile())
    const ids = HOME_SECTIONS.map(({ id }) => id)
    expect(
      wrapper
        .findAll('.landing-home-canvas > section[id]')
        .map(({ element }) => element.id),
    ).toEqual(ids)
    expect(
      wrapper
        .findAllComponents(RouterLinkStub)
        .some((link) => link.props('to') === '/students#kurikulum'),
    ).toBe(true)
  })

  it.each([
    ['about', ABOUT_SECTIONS],
    ['students', STUDENTS_SECTIONS],
    ['services', SERVICES_SECTIONS],
  ] as const)(
    'shows the sections for %s in menu order',
    async (page, sections) => {
      const profile = makeProfile()
      if (profile.employee) {
        profile.employee.leadership = [
          { userId: 'u1', name: 'Budi Santoso', positionName: 'Kepala' },
        ]
      }
      vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue(profile)
      const wrapper = mount(SchoolInformationView, {
        props: { page },
        global: {
          plugins: [[VueQueryPlugin, { queryClient: makeQueryClient() }]],
          stubs: { RouterLink: RouterLinkStub },
        },
      })
      await flushPromises()
      expect(wrapper.get('.landing-page-heading h1').text()).toBe(
        { about: 'Profil', students: 'Siswa', services: 'Layanan' }[page],
      )
      expect(wrapper.get('.landing-page-heading img').attributes('alt')).toBe(
        '',
      )
      expect(
        wrapper
          .findAll('.landing-home-canvas > section[id]')
          .map(({ element }) => element.id),
      ).toEqual(sections.map(({ id }) => id))
      if (page === 'about') {
        expect(wrapper.get('#profil').text()).toContain('Sejarah Madrasah')
        expect(wrapper.text().split('Budi Santoso')).toHaveLength(2)
        expect(wrapper.get('#guru').text()).toContain('Budi Santoso')
        expect(searchLocalProfile(profile, 'budi')[0]?.to).toBe('/about#guru')
      }
      expect(searchLocalProfile(profile, 'pramuka')[0]?.to).toBe('/#ekskul')
    },
  )

  it('leaves out numbers that are still zero', () => {
    const profile = makeProfile()
    if (profile.employee) profile.employee.teacherCount = 0

    const labels = mountHome(profile)
      .findAll('.metric-label')
      .map((label) => label.text())

    expect(labels).toEqual([
      'Siswa aktif',
      'Rombel aktif',
      'Mata pelajaran',
      'Ekstrakurikuler',
    ])
  })

  it('spreads capsules over the whole stage when the facts arrive late', async () => {
    const width = vi
      .spyOn(HTMLElement.prototype, 'clientWidth', 'get')
      .mockReturnValue(1280)
    const wrapper = mount(LandingGravityStage, { props: { pills: [] } })
    await wrapper.setProps({
      pills: Array.from(
        { length: 5 },
        (_, index) => `Fakta madrasah nomor ${index}`,
      ),
    })
    await flushPromises()
    const lastPill = wrapper.findAll('.gravity-pill').at(-1)
    const left = Number(
      lastPill?.attributes('style')?.match(/translate3d\(([\d.]+)px/)?.[1],
    )
    expect(left).toBeGreaterThan(760)
    width.mockRestore()
    wrapper.unmount()
  })

  it('renders static gravity pill list under prefers-reduced-motion', () => {
    vi.spyOn(window, 'matchMedia').mockReturnValue({
      matches: true,
      media: '(prefers-reduced-motion: reduce)',
      onchange: null,
      addListener: vi.fn(),
      removeListener: vi.fn(),
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      dispatchEvent: vi.fn(),
    })

    const wrapper = mount(LandingGravityStage, {
      props: { pills: ["Tahfidz Al-Qur'an", 'Kurikulum Merdeka'] },
    })

    expect(wrapper.find('[data-reduced-motion="true"]').exists()).toBe(true)
    expect(wrapper.find('ul.gravity-static-list').text()).toContain(
      'Kurikulum Merdeka',
    )
  })

  it('filters curriculum subjects and extracurricular tabs', async () => {
    const profile = makeProfile()
    const wrapper = mount(LandingCurriculumSection, {
      props: { academic: profile.academic, loading: false, error: false },
    })

    expect(wrapper.text()).toContain('Matematika')
    await wrapper.get('input[type="search"]').setValue('MTK')
    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).not.toContain('Ilmu Pengetahuan Alam')

    await wrapper.get('input[type="search"]').setValue('')
    const extraTab = wrapper
      .findAll('button[role="tab"]')
      .find((btn) => btn.text() === 'Ekstrakurikuler')
    await extraTab?.trigger('mousedown', { button: 0 })
    expect(wrapper.text()).toContain('Pramuka')
  })

  it('renders typed HomepageSectionDto items for berita, agenda, and galeri with UTC eventDate', () => {
    const wrapper = mount(LandingPortalFeedSection, {
      props: {
        loading: false,
        unavailable: false,
        sections: [
          {
            key: 'berita',
            displayOrder: 1,
            kind: 'post',
            items: [
              {
                id: 'b1',
                type: 'BERITA',
                title: 'Berita Utama',
                slug: 'berita-utama',
                summary: 'Ringkasan berita utama.',
                coverImageUrl: null,
                coverAltText: null,
                category: null,
                authorName: 'Admin',
                publishedAt: '2026-12-01T00:00:00Z',
                isPinned: false,
                tags: [],
              },
            ],
          },
          {
            key: 'agenda',
            displayOrder: 2,
            kind: 'agenda',
            items: [
              {
                id: 'ag1',
                title: 'Ujian Semester',
                slug: 'ujian-semester',
                description: 'Pelaksanaan ujian akhir semester.',
                location: 'Aula Madrasah',
                startTime: '2026-12-15T01:00:00Z',
                endTime: '2026-12-15T05:00:00Z',
                coverImageUrl: null,
                publishedAt: '2026-12-01T00:00:00Z',
              },
            ],
          },
          {
            key: 'galeri',
            displayOrder: 3,
            kind: 'album',
            items: [
              {
                id: 'al1',
                title: 'Album Wisuda',
                slug: 'album-wisuda',
                description: 'Dokumentasi wisuda.',
                eventDate: '2026-12-12',
                photoCount: 14,
                coverImageUrl: null,
                publishedAt: '2026-12-12T00:00:00Z',
              },
            ],
          },
        ],
      },
      global: { stubs: { RouterLink: RouterLinkStub } },
    })

    const linkTargets = wrapper
      .findAllComponents(RouterLinkStub)
      .map((link) => link.props('to'))
    expect(linkTargets).toContain('/news/berita-utama')
    expect(linkTargets).toContain('/agenda/ujian-semester')
    expect(linkTargets).toContain('/gallery/album-wisuda')
    expect(wrapper.text()).toContain('12 Desember 2026 · 14 foto')
  })

  it('loads OpenStreetMap iframe only on click and copies address to clipboard', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined)
    Object.defineProperty(navigator, 'clipboard', {
      value: { writeText },
      configurable: true,
    })

    const profile = makeProfile()
    const wrapper = mount(LandingContactSection, {
      props: {
        identity: profile.identity,
        serviceHours: profile.editorial.about.serviceHours,
      },
    })

    expect(wrapper.find('iframe').exists()).toBe(false)
    await buttonNamed(wrapper, 'Muat peta interaktif').trigger('click')
    expect(wrapper.find('iframe').attributes('src')).toContain(
      'openstreetmap.org/export/embed.html',
    )

    await buttonNamed(wrapper, 'Salin alamat').trigger('click')
    await flushPromises()
    expect(writeText).toHaveBeenCalledWith(profile.identity?.address)
    expect(wrapper.text()).toContain('Alamat madrasah berhasil disalin.')
  })

  it('skips public school profile fetch in HomeView draft mode and renders PublicLayout skip link', async () => {
    const profileSpy = vi
      .spyOn(landingApi, 'getSchoolProfile')
      .mockResolvedValue(makeProfile())
    vi.spyOn(homepageApi, 'getPublic').mockResolvedValue({ sections: [] })
    vi.spyOn(pageApi, 'listPublicNavigation').mockResolvedValue([])

    const draftWrapper = mount(HomeView, {
      props: { mode: 'draft', draftOverride: null },
      global: {
        plugins: [[VueQueryPlugin, { queryClient: makeQueryClient() }]],
        stubs: { RouterLink: RouterLinkStub },
      },
    })
    await flushPromises()
    expect(profileSpy).not.toHaveBeenCalled()
    expect(draftWrapper.text()).not.toContain(
      'Profil madrasah belum bisa dimuat',
    )

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/',
          component: PublicLayout,
          children: [
            {
              path: '',
              name: 'portal-home',
              component: { template: '<div>Home</div>' },
              meta: { fullBleed: true },
            },
            {
              path: 'news',
              name: 'public-news',
              component: { template: '<div>Subpage</div>' },
            },
          ],
        },
      ],
    })
    await router.push('/news')
    await router.isReady()

    const layoutWrapper = mount(PublicLayout, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: makeQueryClient() }]],
      },
    })
    await flushPromises()
    expect(layoutWrapper.get('a[href="#main-content"]').text()).toBe(
      'Langsung ke isi halaman',
    )
    expect(layoutWrapper.get('main#main-content').classes()).toContain(
      'public-page',
    )
    await router.push('/')
    await flushPromises()
    expect(layoutWrapper.get('main#main-content').classes()).not.toContain(
      'public-page',
    )
  })
})
