// @vitest-environment happy-dom
import { enableAutoUnmount, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { landingApi } from '../api/landingApi'
import { SAMPLE_TITLES } from '@/test/servedParts'
import type { PublicSchoolProfile } from '../types'
import LandingWayOnSection from './LandingWayOnSection.vue'

function makeProfile(): PublicSchoolProfile {
  return {
    editorial: {
      hero: {
        headline: 'M',
        description: 'M.',
        primaryCtaLabel: 'D',
        primaryCtaUrl: '/',
        slides: [],
      },
      about: { missions: [] },
      dayActivities: [
        { startTime: '07:00', title: 'Apel', text: 'Berkumpul.' },
      ],
      extracurriculars: undefined,
    },
    syncedAt: '2026-12-12T00:00:00Z',
  } as unknown as PublicSchoolProfile
}

function mountWayOn(profile: PublicSchoolProfile | null) {
  vi.spyOn(landingApi, 'getSchoolProfile').mockResolvedValue(profile!)
  return mount(LandingWayOnSection, {
    props: { profile: profile ?? null },
    global: {
      stubs: { RouterLink: RouterLinkStub },
      plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
}

enableAutoUnmount(afterEach)
afterEach(() => vi.restoreAllMocks())

describe('LandingWayOnSection signposts', () => {
  it('lists only the filled activity parts in the signpost text', () => {
    const wrapper = mountWayOn(makeProfile())
    const activities = wrapper
      .get('.signposts li:nth-child(1) .signpost-text')
      .text()
    expect(activities).toContain('Sehari di madrasah')
    expect(activities).not.toContain('mading')
  })

  it('lists every filled activity part when all are filled', () => {
    const profile = makeProfile()
    profile.editorial.hero.slides = [{ title: 'Foto', alt: '' }]
    profile.editorial.organizations = [{ name: 'O', text: '' }]
    profile.academic = {
      grades: [],
      extracurriculars: [{ id: 'e1', name: 'Pramuka', dayOfWeek: 1 }],
      achievements: [
        { enrollmentId: 'a', semesterId: 's', name: 'Lomba', rank: 'Juara 1' },
      ],
    } as unknown as PublicSchoolProfile['academic']
    vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue(SAMPLE_TITLES)
    const wrapper = mountWayOn(profile)
    const text = wrapper.get('.signposts li:nth-child(1) .signpost-text').text()
    expect(text).toContain('Sehari')
    expect(text).toContain('foto')
    expect(text).toContain('ekskul')
    expect(text).toContain('prestasi')
    expect(text).toContain('cerita')
  })

  it('joins two filled parts without a comma', () => {
    const profile = makeProfile()
    profile.editorial.organizations = [{ name: 'O', text: '' }]
    const wrapper = mountWayOn(profile)
    expect(
      wrapper.get('.signposts li:nth-child(1) .signpost-text').text(),
    ).toBe('Sehari di madrasah dan cerita.')
  })

  it('hides the activities signpost when no activity part is filled', () => {
    const profile = makeProfile()
    profile.editorial.dayActivities = []
    const wrapper = mountWayOn(profile)
    const names = wrapper.findAll('.signpost-name').map((n) => n.text())
    expect(names).not.toContain('Kegiatan')
  })

  it('always shows the info PPDB signpost because kenal-mts is always filled', () => {
    const wrapper = mountWayOn(makeProfile())
    const names = wrapper.findAll('.signpost-name').map((n) => n.text())
    expect(names).toContain('Info PPDB')
  })

  it('lists only the filled admission parts in the signpost text', () => {
    const wrapper = mountWayOn(makeProfile())
    const items = wrapper.findAll('.signpost-name')
    const ppdb = items
      .map((name, index) => ({ name: name.text(), index }))
      .find((item) => item.name === 'Info PPDB')
    expect(ppdb).toBeTruthy()
    const text = wrapper.findAll('.signpost-text')[ppdb!.index].text()
    expect(text).toContain('Kenal MTs')
    expect(text).not.toContain('cara mendaftar')
  })
})
