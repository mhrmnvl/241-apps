// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import type { PublicSchoolProfile } from '../types'
import { landingApi } from '../api/landingApi'
import { homepageApi } from '@/features/homepage/api/homepageApi'
import { pageApi } from '@/features/page/api/pageApi'
import HomeView from '@/features/homepage/views/HomeView.vue'
import PublicLayout from '@/layouts/PublicLayout.vue'
import LandingContactSection from './LandingContactSection.vue'
import LandingCurriculumSection from './LandingCurriculumSection.vue'
import LandingGravityStage from './LandingGravityStage.vue'
import LandingHeroSection from './LandingHeroSection.vue'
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
        primaryCtaLabel: 'Daftar Santri Baru',
        primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
        slides: [
          {
            fileId: null,
            builtInSrc: '/hero/baiat.webp',
            title: "Bai'at Santri",
            caption: 'Upacara ikrar kedisiplinan santri.',
            alt: 'Santri mengikuti upacara baiat',
          },
          {
            fileId: '11111111-1111-4111-8111-111111111111',
            builtInSrc: null,
            title: "Tahfidz Al-Qur'an",
            caption: 'Hafalan rutin setiap pagi.',
            alt: 'Santri menghafal Al-Quran',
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
        { id: 'ex1', name: 'Pramuka', description: 'Kepanduan santri' },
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
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('cycles hero slides and resolves uploaded media URL', async () => {
    const profile = makeProfile()
    const wrapper = mount(LandingHeroSection, {
      props: {
        editorial: profile.editorial,
        identity: profile.identity,
        academic: profile.academic,
      },
    })

    expect(wrapper.get('img').attributes('src')).toBe('/hero/baiat.webp')
    await wrapper.get('button[aria-label="Foto berikutnya"]').trigger('click')
    expect(wrapper.get('img').attributes('src')).toBe(
      '/portal/public/media/11111111-1111-4111-8111-111111111111',
    )
    await wrapper.get('button[aria-label="Foto sebelumnya"]').trigger('click')
    expect(wrapper.get('img').attributes('src')).toBe('/hero/baiat.webp')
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
    await wrapper.get('#curriculum-filter').setValue('MTK')
    expect(wrapper.text()).toContain('Matematika')
    expect(wrapper.text()).not.toContain('Ilmu Pengetahuan Alam')

    await wrapper.get('#curriculum-filter').setValue('')
    const extraTab = wrapper
      .findAll('button[role="tab"]')
      .find((btn) => btn.text() === 'Ekstrakurikuler')
    await extraTab?.trigger('click')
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
    await wrapper.get('.map-load-btn').trigger('click')
    expect(wrapper.find('iframe').attributes('src')).toContain(
      'openstreetmap.org/export/embed.html',
    )

    await wrapper.get('.contact-btn-secondary').trigger('click')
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
      'Profil madrasah sedang tidak dapat dimuat.',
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
      'max-w-5xl',
    )
    await router.push('/')
    await flushPromises()
    expect(layoutWrapper.get('main#main-content').classes()).not.toContain(
      'max-w-5xl',
    )
  })
})
