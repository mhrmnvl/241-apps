// @vitest-environment happy-dom
import { enableAutoUnmount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { mountLoaded } from '@/test/prayerCalendar'
import type { PublicSchoolProfile } from '@/features/landing'
import { landingApi } from '@/features/landing/api/landingApi'
import type { SchoolPageId } from '@/features/landing/data/landingSections'
import SchoolPage from './SchoolPage.vue'

function makeProfile(
  filled: Partial<PublicSchoolProfile['editorial']>,
): PublicSchoolProfile {
  return {
    editorial: {
      hero: {
        headline: 'Judul',
        description: '',
        primaryCtaLabel: 'Daftar',
        primaryCtaUrl: 'https://example.org',
        slides: [],
      },
      about: {},
      ...filled,
    },
    syncedAt: '2026-12-12T00:00:00Z',
  }
}

const FILLED: Partial<PublicSchoolProfile['editorial']> = {
  organizations: [{ name: 'Paguyuban wali', text: 'Bertemu.' }],
  milestones: [{ year: '1999', title: 'Dibuka', text: 'Awalnya.' }],
  dayActivities: [
    { startTime: '07:00', title: 'Apel', text: 'Berbaris.' },
    { startTime: '08:00', title: 'Belajar', text: 'Di kelas.' },
  ],
  letters: [{ name: 'Kartu baru', needs: ['Foto'] }],
  facilities: [{ building: 'FIELD', name: 'Lapangan voli', text: 'Main.' }],
  video: { videoId: 'aB3_-xYz901', title: 'Tur kelas' },
  visit: { days: [1], times: ['10:45'], maxPeople: 5 },
  supportWays: [{ title: 'Kerja bakti', text: 'Datang.' }],
  safetyGuides: { victim: ['Cari Bu Rina.'], witness: [], parent: [] },
}

enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.restoreAllMocks()
  const down = new Error('down')
  vi.spyOn(landingApi, 'getEmployeeMessages').mockRejectedValue(down)
  vi.spyOn(landingApi, 'getAdmission').mockRejectedValue(down)
  vi.spyOn(landingApi, 'getLibraryTitles').mockRejectedValue(down)
  vi.spyOn(landingApi, 'getStories').mockRejectedValue(down)
  vi.spyOn(landingApi, 'getWorks').mockRejectedValue(down)
})

const show = (page: SchoolPageId, filled = {}) =>
  mountLoaded(SchoolPage, { page, profile: makeProfile(filled) })

describe('what the school filled in', () => {
  it.each<[SchoolPageId, string[]]>([
    [
      'about',
      ['#perjalanan Dibuka', '#fasilitas Lapangan voli', '#video Tur kelas'],
    ],
    ['activities', ['#sehari Apel', '#cerita Paguyuban wali']],
    [
      'services',
      ['#surat Kartu baru', '#dukung Kerja bakti', '#aman Cari Bu Rina.'],
    ],
    ['admission', ['#kunjungan 10.45']],
  ])('stands on the page %s without a sign', async (page, expected) => {
    const wrapper = await show(page, FILLED)
    for (const line of expected) {
      const space = line.indexOf(' ')
      const part = wrapper.get(line.slice(0, space))
      expect(part.text()).toContain(line.slice(space + 1))
      expect(part.text()).not.toContain('Contoh')
    }
  })

  it('has no video and no invented hours while the profile is empty', async () => {
    expect((await show('about')).find('#video').exists()).toBe(false)
    const visit = (await show('admission')).get('#kunjungan').text()
    expect(visit).not.toMatch(/\d\d\.\d\d/)
  })
})

it('offers a contact link when the activities page has nothing to show', async () => {
  const empty = { data: [], meta: { page: 1, limit: 1, total: 0, counts: [] } }
  vi.mocked(landingApi.getStories).mockResolvedValue(empty)
  vi.mocked(landingApi.getWorks).mockResolvedValue(empty)
  const wrapper = await show('activities')
  expect(wrapper.findAll('section[id]')).toHaveLength(0)
  expect(wrapper.text()).toContain('Belum ada kegiatan yang bisa dibaca.')
  expect(wrapper.find('.landing-state-shell a').text()).toBe('Hubungi madrasah')
})

describe('a part that does not load', () => {
  it('speaks to the visitor and leaves the other parts alone', async () => {
    const wrapper = await show('activities', FILLED)
    const alert = wrapper.get('.works-section [role="alert"]')
    expect(alert.text()).toContain(
      'Bagian ini belum bisa dimuat. Coba lagi sebentar lagi.',
    )
    expect(alert.get('button').text()).toBe('Coba lagi')
    expect(wrapper.text()).not.toContain('Data yang ada tidak hilang')
    expect(wrapper.get('#sehari').text()).toContain('Apel')
  })
})
