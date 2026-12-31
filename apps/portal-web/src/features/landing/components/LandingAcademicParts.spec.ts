import { readFileSync } from 'node:fs'
import path from 'node:path'
// @vitest-environment happy-dom
import { SelectFilter } from '@mts241alikhlash/ui'
import { enableAutoUnmount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { agendaApi } from '@/features/agenda/api/agendaApi'
import { prayerCalendarApi } from '@/shared/api/prayerCalendarApi'
import {
  SAMPLE_ACHIEVEMENTS,
  SAMPLE_CALENDAR_ENTRIES,
  SAMPLE_TIMETABLE,
} from '@/test/academicParts'
import { buttonNamed } from '@/test/buttonNamed'
import { mountLoaded, SAMPLE_CALENDAR } from '@/test/prayerCalendar'
import SchoolStudentSections from '@/features/homepage/components/SchoolStudentSections.vue'
import { landingApi } from '../api/landingApi'
import LandingAchievementsSection from './LandingAchievementsSection.vue'
import LandingCalendarSection from './LandingCalendarSection.vue'
import LandingVisitorGuide from './LandingVisitorGuide.vue'

const CLASS_KEY = 'portal-class'
const MONDAY_EIGHT = '2026-12-28T01:00:00Z'
const meta = { page: 1, limit: 20, total: 0 }

const openStudents = (timetable = SAMPLE_TIMETABLE) =>
  mountLoaded(SchoolStudentSections, {
    profile: {
      editorial: {},
      academic: { grades: [], extracurriculars: [], timetable },
    },
  })

enableAutoUnmount(afterEach)
beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers({
    toFake: ['Date', 'setInterval', 'clearInterval'],
    now: new Date(MONDAY_EIGHT),
  })
  vi.spyOn(prayerCalendarApi, 'get').mockResolvedValue(SAMPLE_CALENDAR)
  vi.spyOn(agendaApi, 'listPublic').mockResolvedValue({ data: [], meta })
  vi.spyOn(landingApi, 'getLibraryTitles').mockResolvedValue([])
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('timetable', () => {
  it('marks the running lesson and moves on with the clock', async () => {
    const wrapper = await openStudents()
    const running = () => wrapper.get('[aria-current="time"]').text()
    expect(running()).toContain('Matematika')
    expect(running()).toContain('08.00')
    vi.advanceTimersByTime(60 * 60_000)
    await flushPromises()
    expect(running()).toContain('Istirahat')
    await buttonNamed(wrapper, 'Selasa').trigger('click')
    expect(wrapper.find('[aria-current="time"]').exists()).toBe(false)
    expect(wrapper.get('.lessons').text()).toContain('IPA')
  })

  it('opens the first school day when there is no school today', async () => {
    vi.setSystemTime(new Date('2026-12-27T01:00:00Z'))
    const wrapper = await openStudents()
    expect(wrapper.get('#jadwal .marker-tab[aria-pressed="true"]').text()).toBe(
      'Senin',
    )
    expect(wrapper.find('[aria-current="time"]').exists()).toBe(false)
  })

  it('opens the class that this device remembers', async () => {
    localStorage.setItem(CLASS_KEY, encodeURIComponent('VIII, B'))
    const wrapper = await openStudents()
    expect(wrapper.get('.lessons').text()).toContain('IPS')
    expect(wrapper.get('[role="combobox"]').text()).toContain('VIII, B')
  })

  it('keeps the class that was chosen for the next visit', async () => {
    const wrapper = await openStudents()
    wrapper.getComponent(SelectFilter).vm.$emit('update:modelValue', 'VIII, B')
    await flushPromises()
    expect(wrapper.get('.lessons').text()).toContain('IPS')
    expect(wrapper.get('.morning-day').text()).toBe('Senin, kelas VIII, B')
    expect((await openStudents()).get('.lessons').text()).toContain('IPS')
  })

  it('opens the first class when the remembered one is gone', async () => {
    localStorage.setItem(CLASS_KEY, 'IX-Z')
    expect((await openStudents()).get('.lessons').text()).toContain(
      'Matematika',
    )
  })

  it('names the only class without a choice', async () => {
    const wrapper = await openStudents(SAMPLE_TIMETABLE.slice(0, 1))
    expect(wrapper.find('[role="combobox"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('Kelas VII-A')
  })

  it('goes away without lessons', async () => {
    expect((await openStudents([])).find('#jadwal').exists()).toBe(false)
  })
})

describe('getting ready', () => {
  const bell = async () => {
    const wrapper = await openStudents()
    return [
      wrapper.get('.morning-step--bell strong').text(),
      wrapper.get('.morning-day').text(),
    ]
  }

  it('counts back from the first lesson of tomorrow', async () => {
    expect(await bell()).toEqual(['07.00', 'Selasa, kelas VII-A'])
  })

  it('counts for the next school day when tomorrow is free', async () => {
    vi.setSystemTime(new Date('2027-01-01T01:00:00Z'))
    expect(await bell()).toEqual(['07.15', 'Senin, kelas VII-A'])
  })

  it('follows the class of the timetable', async () => {
    localStorage.setItem(CLASS_KEY, encodeURIComponent('VIII, B'))
    expect(await bell()).toEqual(['06.45', 'Senin, kelas VIII, B'])
  })

  it('goes away without lessons, and so do its links', async () => {
    expect((await openStudents([])).find('#besok').exists()).toBe(false)
    const guide = async (hasTimetable: boolean) =>
      (await mountLoaded(LandingVisitorGuide, { hasTimetable })).text()
    expect(await guide(true)).toContain('Jam belajar')
    expect(await guide(true)).toContain('Persiapan untuk besok')
    expect(await guide(false)).not.toContain('Jam belajar')
    expect(await guide(false)).not.toContain('Persiapan untuk besok')
  })
})

describe('achievements', () => {
  const open = (achievements = SAMPLE_ACHIEVEMENTS) =>
    mountLoaded(LandingAchievementsSection, { achievements })

  it('tells what is known and filters by field', async () => {
    const wrapper = await open()
    const items = () => wrapper.findAll('.shelf-item').map((i) => i.text())
    expect(items()[0]).toMatch(
      /Futsal Cup.*Juara 1, Kabupaten, 2 Oktober 2026/s,
    )
    expect(items()[2]).toBe('Lomba Lain')
    expect(wrapper.findAll('.marker-tab').map((tab) => tab.text())).toEqual([
      'Semua',
      'Olahraga',
      'Seni',
    ])
    expect(wrapper.text()).not.toContain('Contoh')
    await buttonNamed(wrapper, 'Seni').trigger('click')
    expect(items()).toEqual(['Lomba Poster'])
  })

  it('has no choice for a single field and goes away when empty', async () => {
    const wrapper = await open(SAMPLE_ACHIEVEMENTS.slice(0, 1))
    expect(wrapper.find('.marker-tab').exists()).toBe(false)
    expect((await open([])).find('section').exists()).toBe(false)
  })
})

describe('calendar', () => {
  const open = async (day: string) => {
    const wrapper = await mountLoaded(LandingCalendarSection, {
      entries: SAMPLE_CALENDAR_ENTRIES,
    })
    await wrapper.get(`[aria-label*="${day}"]`).trigger('click')
    return wrapper
  }

  it('tells the entries of the two apps apart by a word', async () => {
    vi.spyOn(agendaApi, 'listPublic').mockImplementation(({ scope }) =>
      Promise.resolve({
        data:
          scope === 'upcoming'
            ? [
                {
                  id: 'a',
                  title: 'Rapat wali',
                  slug: 'rapat-wali',
                  description: '',
                  location: 'Aula',
                  startTime: '2026-12-30T01:00:00Z',
                  endTime: '2026-12-30T03:00:00Z',
                  coverImageUrl: null,
                  publishedAt: MONDAY_EIGHT,
                },
              ]
            : [],
        meta,
      }),
    )
    const wrapper = await open('30 Desember 2026')
    const events = wrapper.findAll('.calendar-events li').map((e) => e.text())
    expect(events).toHaveLength(2)
    expect(events[0]).toMatch(/Agenda.*Rapat wali/s)
    expect(events[1]).toMatch(/Kalender akademik.*Libur Akhir Tahun/s)
    const day = wrapper.get('[aria-label*="30 Desember 2026"]')
    expect(day.attributes('aria-label')).toContain(
      '1 agenda, 1 dari kalender akademik',
    )
    expect(day.classes()).toContain('calendar-day--event')
    expect(day.classes()).toContain('calendar-day--academic')
    expect(wrapper.findAll('.calendar-day--academic')).toHaveLength(3)
  })

  it('names the hours of an entry', async () => {
    expect(
      (await open('19 Desember 2026')).get('.calendar-events').text(),
    ).toBe('Kalender akademikPembagian RaporKegiatan, 08.00 sampai 11.00')
  })

  it('keeps the academic entries when the agenda does not load', async () => {
    vi.spyOn(agendaApi, 'listPublic').mockRejectedValue(new Error('down'))
    const wrapper = await open('19 Desember 2026')
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.get('.calendar-events').text()).toContain('Pembagian Rapor')
  })
})

describe('names on the trophy shelf', () => {
  it('keeps at least 16 px between neighbours', () => {
    const styles = readFileSync(
      path.resolve(import.meta.dirname, '../styles/landing-achievements.css'),
      'utf8',
    )
    const gap = /\.shelf \{[^}]*--row-gap: ([\d.]+)rem/.exec(styles)?.[1]
    expect(Number(gap)).toBeGreaterThanOrEqual(1)
  })
})
