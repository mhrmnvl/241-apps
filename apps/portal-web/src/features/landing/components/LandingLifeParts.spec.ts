// @vitest-environment happy-dom
import { enableAutoUnmount, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { Slider } from '@mts241alikhlash/ui/slider'
import { buttonNamed } from '@/test/buttonNamed'
import LandingClubsSection from './LandingClubsSection.vue'
import LandingDaySection from './LandingDaySection.vue'
import LandingLettersSection from './LandingLettersSection.vue'
import LandingSafetySection from './LandingSafetySection.vue'
import LandingSupportSection from './LandingSupportSection.vue'
import LandingVisitSection from './LandingVisitSection.vue'

const CONTACT = { phone: '081200000000', email: null }

enableAutoUnmount(afterEach)
beforeEach(() => {
  vi.useFakeTimers()
  vi.setSystemTime('2026-12-31T01:00:00Z')
})
afterEach(() => vi.useRealTimers())

describe('a day of the school', () => {
  const activity = (startTime: string) => ({
    startTime,
    title: `Mulai ${startTime}`,
    text: 'Isinya.',
  })

  it('starts at the first activity and never shows an empty moment', async () => {
    const wrapper = mount(LandingDaySection, {
      props: { dayActivities: [activity('08:15'), activity('21:00')] },
    })
    expect(wrapper.text()).not.toContain('Contoh')
    expect(wrapper.get('.day-clock').text()).toBe('08.15')
    expect(wrapper.get('.day-title').text()).toBe('Mulai 08:15')
    expect(wrapper.getComponent(Slider).props('min')).toBe(495)
    await wrapper.findAll('.day-stops button')[1]?.trigger('click')
    expect(wrapper.get('.day-title').text()).toBe('Mulai 21:00')
    await buttonNamed(wrapper, 'Putar sehari').trigger('click')
    expect(wrapper.get('.day-clock').text()).toBe('08.15')
  })

  it('shows a single activity without anything to play', () => {
    const wrapper = mount(LandingDaySection, {
      props: { dayActivities: [activity('21:00')] },
    })
    expect(wrapper.get('.day-clock').text()).toBe('21.00')
    expect(wrapper.get('.day-title').text()).toBe('Mulai 21:00')
    expect(wrapper.find('.day-timeline').exists()).toBe(false)
    expect(wrapper.find('.day-play').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Geser')
  })
})

describe('the times of a club', () => {
  it('names day, hours and place, and nothing without a schedule', () => {
    const club = { description: null }
    const wrapper = mount(LandingClubsSection, {
      props: {
        extracurriculars: [
          {
            ...club,
            id: '1',
            name: 'Futsal',
            schedules: [
              {
                dayOfWeek: 1,
                startTime: '15:30',
                endTime: '17:00',
                place: 'Lapangan',
              },
              {
                dayOfWeek: 7,
                startTime: '08:00',
                endTime: '09:00',
                place: null,
              },
            ],
          },
          { ...club, id: '2', name: 'Karate', schedules: [] },
          { ...club, id: '3', name: 'Panahan' },
        ],
      },
    })
    expect(wrapper.findAll('.club-time').map((time) => time.text())).toEqual([
      'Senin, 15.30 sampai 17.00, Lapangan',
      'Minggu, 08.00 sampai 09.00',
    ])
    expect(wrapper.findAll('.club-text')).toHaveLength(0)
  })
})

describe('letters of the school', () => {
  it('shows them without a sign and asks for the chosen one', async () => {
    const wrapper = mount(LandingLettersSection, {
      props: {
        ...CONTACT,
        letters: [
          { name: 'Surat Rekomendasi', needs: ['Rapor'] },
          { name: 'Kartu baru', needs: ['Foto', 'Laporan hilang'] },
        ],
      },
    })
    expect(wrapper.text()).not.toContain('Contoh')
    expect(wrapper.findAll('[role="checkbox"]')).toHaveLength(1)
    const message = () =>
      decodeURIComponent(wrapper.get('a').attributes('href') ?? '')
    expect(message()).toContain('tentang surat rekomendasi.')
    await buttonNamed(wrapper, 'Kartu baru').trigger('click')
    expect(wrapper.get('.letters-state').text()).toBe('2 syarat lagi.')
  })
})

describe('ways to help', () => {
  const mountWays = (count: number) =>
    mount(LandingSupportSection, {
      props: {
        supportWays: Array.from({ length: count }, (_, index) => ({
          title: `Cara ${index}`,
          text: 'Caranya.',
        })),
      },
      global: { stubs: { RouterLink: RouterLinkStub } },
    })

  it('counts the ways of the school, and keeps its own four without a sign', () => {
    expect(mountWays(2).findAll('.support-way')).toHaveLength(2)
    expect(mountWays(2).text()).toContain('Dua cara yang')
    expect(mountWays(0).text()).toContain('Berbagi ilmu')
    expect(mountWays(0).text()).toContain('Empat cara yang')
    expect(mountWays(0).text()).not.toContain('Contoh')
  })
})

describe('safety steps', () => {
  it('uses the steps of the school and its own text for an empty list', async () => {
    const wrapper = mount(LandingSafetySection, {
      props: {
        safetyGuides: { victim: ['Cari Bu Rina.'], witness: [], parent: [] },
      },
    })
    expect(wrapper.get('.safety-steps').text()).toBe('Cari Bu Rina.')
    await buttonNamed(wrapper, 'Saya orang tua').trigger('click')
    expect(wrapper.findAll('.safety-steps li')).toHaveLength(4)
    expect(wrapper.text()).not.toContain('Contoh')
  })
})

describe('a visit', () => {
  it('offers only the days, times and number of people of the school', async () => {
    const wrapper = mount(LandingVisitSection, {
      props: {
        ...CONTACT,
        visit: { days: [3, 7], times: ['10:00', '14:15'], maxPeople: 3 },
      },
    })
    const names = wrapper
      .findAll('.visit-day')
      .map((day) => day.attributes('aria-label') ?? '')
    expect(names).toHaveLength(10)
    expect(names.slice(0, 2)).toEqual([
      'Minggu, 3 Januari 2027',
      'Rabu, 6 Januari 2027',
    ])
    await buttonNamed(wrapper, '14.15').trigger('click')
    const people = wrapper.get('[role="slider"]')
    expect(people.attributes('aria-valuemax')).toBe('3')
    await nextTick()
    expect(wrapper.get('.visit-plan').text()).toBe(
      'Minggu, 3 Januari 2027 pukul 14.15, 2 orang',
    )
  })

  it('asks for one person when no more may come', () => {
    const wrapper = mount(LandingVisitSection, {
      props: {
        ...CONTACT,
        visit: { days: [1], times: ['10:00'], maxPeople: 1 },
      },
    })
    expect(wrapper.find('[role="slider"]').exists()).toBe(false)
    expect(wrapper.get('.visit-plan').text()).toContain('1 orang')
  })

  it('invents no hours: without a plan of the school only the contact stays', () => {
    const wrapper = mount(LandingVisitSection, { props: CONTACT })
    expect(wrapper.find('.visit-choices').exists()).toBe(false)
    expect(wrapper.text()).not.toMatch(/\d\d\.\d\d/)
    const link = decodeURIComponent(wrapper.get('a').attributes('href') ?? '')
    expect(link).toContain('Kapan kami bisa datang?')
  })
})
