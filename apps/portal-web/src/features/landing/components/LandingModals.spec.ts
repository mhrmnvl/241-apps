// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, RouterLinkStub } from '@vue/test-utils'
import { ssoService } from '@mts241alikhlash/platform/auth'
import type { PublicSchoolProfile } from '../types'
import { landingApi } from '../api/landingApi'
import LandingHeader from './LandingHeader.vue'
import LandingMenuModal from './LandingMenuModal.vue'
import LandingSearchModal from './LandingSearchModal.vue'

function makeProfile(): PublicSchoolProfile {
  return {
    editorial: {
      hero: {
        headline: 'Hero',
        description: 'Desc',
        primaryCtaLabel: 'Daftar',
        primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
        slides: [],
      },
      about: {
        principalGreetingTitle: null,
        principalGreetingBody: null,
        principalPhotoFileId: null,
        history: null,
        vision: null,
        missions: [],
        accreditation: null,
        serviceHours: null,
      },
      highlights: [
        { title: 'Tahfidz Al-Quran', description: 'Program hafalan intensif' },
      ],
      gravityPills: [],
    },
    identity: {
      name: 'MTs Persis 241 Al-Ikhlash',
      address: 'Jl. Raya Al-Ikhlash No. 241',
    },
    academic: {
      academicYear: { name: '2026/2027' },
      curricula: ['Kurikulum Merdeka'],
      primaryCurriculumName: 'Kurikulum Merdeka',
      classroomCount: 6,
      classrooms: [],
      subjectCount: 10,
      grades: [
        {
          id: 'g7',
          name: 'Kelas VII',
          level: 7,
          curriculumName: null,
          subjectGroups: [
            {
              label: 'Umum',
              subjects: [{ code: 'MTK', name: 'Matematika' }],
            },
          ],
        },
      ],
      extracurriculars: [{ id: 'e1', name: 'Pramuka', description: null }],
    },
    employee: null,
    student: null,
    syncedAt: '2026-12-12T00:00:00Z',
  }
}

describe('Landing modals and header shortcuts', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    vi.restoreAllMocks()
  })

  afterEach(() => {
    vi.useRealTimers()
    vi.restoreAllMocks()
  })

  it('opens LandingSearchModal via Cmd/Ctrl+K shortcut in LandingHeader', async () => {
    const wrapper = mount(LandingHeader, {
      props: { navItems: [], profile: makeProfile() },
      global: { stubs: { RouterLink: RouterLinkStub } },
    })

    expect(wrapper.find('[role="dialog"]').exists()).toBe(false)
    window.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'k', ctrlKey: true }),
    )
    await flushPromises()
    expect(wrapper.find('#landing-search-title').exists()).toBe(true)
    wrapper.unmount()
  })

  it('shows instant local hits, debounces remote search at 250ms, and retries on error', async () => {
    const searchSpy = vi
      .spyOn(landingApi, 'search')
      .mockRejectedValueOnce(new Error('network'))
      .mockResolvedValueOnce({
        posts: [
          {
            id: 'p1',
            type: 'BERITA',
            title: 'Olimpiade Matematika',
            slug: 'olimpiade-matematika',
            summary: 'Santri raih medali emas.',
            coverImageUrl: null,
            coverAltText: null,
            category: null,
            authorName: 'Admin',
            publishedAt: '2026-12-01T00:00:00Z',
            isPinned: false,
            tags: [],
          },
        ],
        pages: [],
        agendas: [],
        albums: [],
      })

    const wrapper = mount(LandingSearchModal, {
      props: { open: true, profile: makeProfile() },
      global: { stubs: { RouterLink: RouterLinkStub } },
    })

    const input = wrapper.get('#landing-search-input')
    await input.setValue('M')
    vi.advanceTimersByTime(300)
    await flushPromises()
    expect(searchSpy).not.toHaveBeenCalled()

    await input.setValue('Matematika')
    expect(wrapper.text()).toContain('MTK Matematika')
    expect(searchSpy).not.toHaveBeenCalled()

    vi.advanceTimersByTime(250)
    await flushPromises()
    expect(searchSpy).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain(
      'Gagal mencari di arsip berita dan halaman.',
    )

    await wrapper.get('.search-retry-btn').trigger('click')
    await flushPromises()
    expect(searchSpy).toHaveBeenCalledTimes(2)
    expect(wrapper.text()).toContain('Olimpiade Matematika')
  })

  it('renders LandingMenuModal PPDB CTA, accounts SSO URL, and normalized CMS nav links', () => {
    vi.spyOn(ssoService, 'accountsUrl').mockReturnValue(
      'https://accounts.mts241alikhlash.sch.id/',
    )

    const wrapper = mount(LandingMenuModal, {
      props: {
        open: true,
        identity: makeProfile().identity ?? null,
        navItems: [
          { id: 'n1', label: 'Berita CMS', href: '/berita', isExternal: false },
          {
            id: 'n2',
            label: 'Situs Eksternal',
            href: 'https://example.com',
            isExternal: true,
          },
        ],
      },
      global: { stubs: { RouterLink: RouterLinkStub } },
    })

    expect(wrapper.get('.menu-primary-cta').attributes('href')).toBe(
      'https://admission.mts241alikhlash.sch.id',
    )
    expect(wrapper.get('.menu-secondary-cta').attributes('href')).toBe(
      'https://accounts.mts241alikhlash.sch.id/',
    )
    const links = wrapper
      .findAllComponents(RouterLinkStub)
      .map((link) => link.props('to'))
    expect(links).toContain('/news')
  })
})
