// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createMemoryHistory, createRouter } from 'vue-router'
import SchoolInformationView from '@/features/homepage/views/SchoolInformationView.vue'
import { buttonNamed } from '@/test/buttonNamed'
import {
  EMPTY_ADMISSION,
  SAMPLE_ADMISSION,
  SAMPLE_TITLES,
} from '@/test/servedParts'
import { landingApi } from '../api/landingApi'
import type { SchoolPageId } from '../data/landingSections'
import type { PublicSchoolProfile, SchoolProfileEditorial } from '../types'
import { searchLocalProfile } from '../utils/localProfileSearch'
import LandingDownloadsSection from './LandingDownloadsSection.vue'
import LandingPill from './LandingPill.vue'
import LandingStructureSection from './LandingStructureSection.vue'

const FILE_ID = '33333333-3333-4333-8333-333333333333'
const HEAD = { id: 'r1', name: 'Mudir', duty: 'Memimpin.', level: 1 }
const DEPUTY = { id: 'r2', name: 'Wakil mudir', duty: 'Membantu.', level: 2 }
const CLERK = { id: 'r3', name: 'Petugas surat', duty: 'Surat.', level: 3 }
const NEED = { label: 'Minta surat', roleId: 'r3' }

function makeProfile(
  lists: Pick<SchoolProfileEditorial, 'structure' | 'downloads'> = {},
): PublicSchoolProfile {
  return {
    editorial: {
      hero: {
        headline: 'Madrasah',
        description: 'Madrasah.',
        primaryCtaLabel: 'Daftar',
        primaryCtaUrl: '/',
        slides: [],
      },
      about: { missions: [] },
      ...lists,
    },
    syncedAt: '2026-12-12T00:00:00Z',
  }
}

function makeRouter() {
  return createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:page*', component: { template: '<i />' } }],
  })
}

function mountStructure(
  roles = [HEAD, DEPUTY, CLERK],
  needs = [NEED, { label: 'Lapor', roleId: 'r1' }],
) {
  return mount(LandingStructureSection, {
    props: { structure: { roles, needs } },
    global: { plugins: [makeRouter()] },
  })
}

async function openPage(page: SchoolPageId, profile: PublicSchoolProfile) {
  vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue(profile)
  const router = makeRouter()
  await router.push(`/${page}`)
  const wrapper = mount(
    {
      components: { LandingPill, SchoolInformationView },
      template: `<header class="landing-header" /><LandingPill /><main id="main-content"><SchoolInformationView page="${page}" /></main>`,
    },
    {
      attachTo: document.body,
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    },
  )
  await flushPromises()
  window.dispatchEvent(new Event('scroll'))
  await flushPromises()
  const picker = wrapper.find('.pill-part')
  if (picker.exists()) await picker.trigger('keydown', { key: 'Enter' })
  await flushPromises()
  const names = [...document.querySelectorAll('[role="menuitem"]')].map(
    (item) => item.textContent?.trim(),
  )
  return { names, wrapper }
}

beforeEach(() => {
  vi.spyOn(landingApi, 'getAdmission').mockResolvedValue(EMPTY_ADMISSION)
  vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue([])
})

afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

it.each([
  [{ vision: '  ', missions: ['  '] }, [], false],
  [{ missions: [' ', 'Misi madrasah.'] }, [], true],
  [
    {
      vision: 'Visi madrasah.',
      missions: ['Misi madrasah.'],
      principalGreetingBody: 'Selamat datang.',
      history: 'Berdiri pada 1999.',
      accreditation: { grade: 'A' },
    },
    ['Sambutan Kepala Madrasah', 'Sejarah Madrasah', 'Akreditasi'],
    true,
  ],
] as const)(
  'shows only filled profile rows for %j',
  async (about, headings, hasVision) => {
    const profile = makeProfile()
    profile.editorial.about = { ...about, missions: [...about.missions] }
    const { names, wrapper } = await openPage('about', profile)
    const details = wrapper.get('#profil')
    expect(details.text()).toContain('Mengenal')
    expect(details.text()).not.toContain('Belum diisi')
    expect(
      details.findAll('.editorial-heading').map((heading) => heading.text()),
    ).toEqual(headings)
    expect(wrapper.find('#visi-misi').exists()).toBe(hasVision)
    expect(names.includes('Visi dan misi')).toBe(hasVision)
    expect(
      searchLocalProfile(profile, 'visi dan misi').some(
        ({ to }) => to === '/about#visi-misi',
      ),
    ).toBe(hasVision)
    if (hasVision && !profile.editorial.about.vision?.trim()) {
      expect(wrapper.get('#visi-misi .vision-lines').text()).toBe(
        'Misi madrasah.',
      )
      const section = wrapper.get('#visi-misi')
      expect(section.text()).not.toContain('Pilih bagian gerbang')
      expect(section.find('[aria-label="Bagian gerbang"]').exists()).toBe(false)
      expect(section.find('button').exists()).toBe(false)
      expect(section.find('.choice-arrow').exists()).toBe(false)
      expect(section.get('.vision-gate').attributes('aria-hidden')).toBe('true')
    }
    wrapper.unmount()
  },
)

describe('structure of the school', () => {
  it('shows the own roles and opens the one of the first need', () => {
    const wrapper = mountStructure()
    expect(
      wrapper.findAll('.structure-role').map((role) => role.text()),
    ).toEqual(['Mudir', 'Wakil mudir', 'Petugas surat'])
    expect(wrapper.get('.structure-role[aria-pressed="true"]').text()).toBe(
      'Petugas surat',
    )
    expect(wrapper.get('.marker-chip[aria-pressed="true"]').text()).toBe(
      'Minta surat',
    )
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('opens the top role and asks for no need when there are none', () => {
    const wrapper = mountStructure([CLERK, HEAD], [])
    expect(wrapper.get('.structure-detail').text()).toContain('Memimpin.')
    expect(wrapper.find('.explorer-tabs').exists()).toBe(false)
    expect(wrapper.get('.section-lead').text()).not.toContain('urusan')
  })

  it('joins the rows that exist when a level is missing', () => {
    const wrapper = mountStructure([HEAD, CLERK])
    expect(wrapper.findAll('.structure-level')).toHaveLength(2)
    expect(mountStructure([HEAD], []).findAll('.structure-level')).toHaveLength(
      1,
    )
  })

  it('leads to the questions inside of the site', async () => {
    const wrapper = mountStructure()
    await buttonNamed(wrapper, 'Kirim pertanyaan').trigger('click')
    await flushPromises()
    expect(wrapper.vm.$router.currentRoute.value.fullPath).toBe(
      '/admission#tanya-jawab',
    )
  })

  it('is on the page, in the pill and in the search only with roles', async () => {
    const empty = makeProfile({ structure: { roles: [], needs: [] } })
    for (const profile of [empty, makeProfile()]) {
      const { names, wrapper } = await openPage('about', profile)
      expect(wrapper.find('#struktur').exists()).toBe(false)
      expect(names).not.toContain('Guru')
      expect(names).not.toContain('Siapa mengurus apa')
      expect(searchLocalProfile(profile, 'siapa mengurus')).toEqual([])
      wrapper.unmount()
    }
    expect(searchLocalProfile(null, 'siapa mengurus')).toEqual([])

    const filled = makeProfile({ structure: { roles: [HEAD], needs: [] } })
    const { names, wrapper } = await openPage('about', filled)
    expect(wrapper.find('#struktur').exists()).toBe(true)
    expect(names).toContain('Siapa mengurus apa')
    expect(searchLocalProfile(filled, 'siapa mengurus')[0]?.to).toBe(
      '/about#struktur',
    )
    wrapper.unmount()
  })
})

describe('parts of the other apps', () => {
  it('shows the admission part in the pill only when filled', async () => {
    const empty = await openPage('admission', makeProfile())
    expect(empty.wrapper.find('#ppdb').exists()).toBe(false)
    expect(empty.names).not.toContain('PPDB')
    empty.wrapper.unmount()

    vi.spyOn(landingApi, 'getAdmission').mockResolvedValue(SAMPLE_ADMISSION)
    const filled = await openPage('admission', makeProfile())
    expect(filled.wrapper.find('#ppdb').exists()).toBe(true)
    expect(filled.names).toContain('PPDB')
    filled.wrapper.unmount()
  })

  it('hides the whole students pill when no section is filled', async () => {
    const empty = await openPage('students', makeProfile())
    expect(empty.wrapper.find('#perpustakaan').exists()).toBe(false)
    expect(empty.names).not.toContain('Perpustakaan')
    expect(empty.wrapper.find('.pill-part').exists()).toBe(false)
    empty.wrapper.unmount()

    vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue(SAMPLE_TITLES)
    const filled = await openPage('students', makeProfile())
    expect(filled.wrapper.find('#perpustakaan').exists()).toBe(true)
    expect(filled.names).toContain('Perpustakaan')
    filled.wrapper.unmount()
  })
})

describe('downloads', () => {
  const downloads = [
    { title: 'Tata tertib', description: 'Aturan harian.', fileId: FILE_ID },
  ]

  it('opens each file at its public address and says that it is a PDF', async () => {
    const { wrapper } = await openPage('services', makeProfile({ downloads }))
    const link = buttonNamed(wrapper, 'Buka Tata tertib (PDF)')
    expect(link.attributes('href')).toBe(`/portal/public/media/${FILE_ID}`)
    const part = wrapper.get('#unduhan').text()
    expect(part).toContain('Aturan harian.')
    expect(part).not.toContain('Contoh')
    expect(part).not.toContain('belum tersedia')
    wrapper.unmount()
  })

  it('keeps only the brochure when there are none', async () => {
    const { names, wrapper } = await openPage('services', makeProfile())
    const part = wrapper.get('#unduhan')
    expect(part.find('.downloads').exists()).toBe(false)
    expect(part.text()).not.toContain('Contoh')
    expect(part.find('a[href="/brochure"]').exists()).toBe(true)
    expect(names).toContain('Unduhan')
    wrapper.unmount()
  })

  it('gives no link while a draft file has no address yet', () => {
    const wrapper = mount(LandingDownloadsSection, {
      props: { downloads, mediaUrls: {} },
      global: {
        plugins: [
          makeRouter(),
          [VueQueryPlugin, { queryClient: new QueryClient() }],
        ],
      },
    })
    expect(wrapper.text()).toContain('Tata tertib')
    expect(wrapper.findAll('.downloads a')).toHaveLength(0)
  })
})
