// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { Slider } from '@mts241alikhlash/ui/slider'
import { nextTick } from 'vue'
import { buttonNamed } from '@/test/buttonNamed'
import { mountLoaded } from '@/test/prayerCalendar'
import { landingApi } from '../api/landingApi'
import type { SchoolProfileAbout } from '../types'
import canteenDrawing from '../assets/coretan-campus-canteen.svg'
import LandingClubsSection from './LandingClubsSection.vue'
import LandingCurriculumSection from './LandingCurriculumSection.vue'
import LandingDaySection from './LandingDaySection.vue'
import LandingFacilitiesSection from './LandingFacilitiesSection.vue'
import LandingPeopleSection from './LandingPeopleSection.vue'
import LandingVisionSection from './LandingVisionSection.vue'

function about(values: Partial<SchoolProfileAbout> = {}): SchoolProfileAbout {
  return {
    principalGreetingTitle: null,
    principalGreetingBody: null,
    principalPhotoFileId: null,
    history: null,
    vision: null,
    missions: [],
    accreditation: null,
    serviceHours: null,
    ...values,
  }
}

beforeEach(() => vi.useFakeTimers())
afterEach(() => vi.useRealTimers())

describe('a day at school', () => {
  it('follows the slider and the buttons below it', async () => {
    const wrapper = mount(LandingDaySection)
    const slider = wrapper.getComponent(Slider)
    slider.vm.$emit('update:modelValue', [725])
    await nextTick()
    expect(wrapper.get('.day-clock').text()).toBe('12.05')
    expect(wrapper.get('.day-title').text()).toBe('Zuhur berjamaah')
    expect(wrapper.get('[role="slider"]').attributes('aria-valuetext')).toBe(
      '12.05, Zuhur berjamaah',
    )

    await wrapper.findAll('.day-stops button').at(-1)?.trigger('click')
    expect(wrapper.get('.day-title').text()).toBe('Malam mabit')
  })

  it('stops playing when the slider is touched or moved with a key', async () => {
    const wrapper = mount(LandingDaySection)
    const play = buttonNamed(wrapper, 'Putar sehari')
    for (const event of ['pointerdown', 'keydown']) {
      await play.trigger('click')
      expect(play.text()).toBe('Jeda')
      await wrapper.get('[role="slider"]').trigger(event)
      expect(play.text()).toBe('Putar sehari')
    }
  })

  it('plays to the end of the day, stops there and starts again', async () => {
    const wrapper = mount(LandingDaySection)
    const play = buttonNamed(wrapper, 'Putar sehari')

    await play.trigger('click')
    await vi.advanceTimersByTimeAsync(60_000)
    expect(wrapper.get('.day-clock').text()).toBe('21.00')
    expect(play.text()).toBe('Putar sehari')
    expect(vi.getTimerCount()).toBe(0)

    await play.trigger('click')
    expect(wrapper.get('.day-clock').text()).toBe('05.00')
    wrapper.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })
})

describe('vision and missions', () => {
  it('shows the texts of the school without the sample tag', async () => {
    const wrapper = mount(LandingVisionSection, {
      props: {
        about: about({ vision: 'Visi asli.', missions: ['Misi asli.'] }),
      },
    })

    expect(wrapper.get('.vision-lines').text()).toBe('Visi asli.')
    await buttonNamed(wrapper, 'Misi').trigger('click')
    expect(wrapper.get('.vision-lines').text()).toBe('Misi asli.')
  })

  it('marks what the school has not written yet as a sample', async () => {
    const wrapper = mount(LandingVisionSection, {
      props: { about: about({ vision: '  ' }) },
    })

    expect(wrapper.get('.vision-lines').text()).toContain('Contoh')
    await wrapper.get('.vision-band--1').trigger('click')
    expect(wrapper.findAll('.vision-list li')).toHaveLength(3)
    expect(wrapper.get('.vision-lines').text()).toContain('Contoh')
  })
})

describe('people', () => {
  beforeEach(() => {
    vi.spyOn(landingApi, 'getEmployeeMessages').mockResolvedValue([])
  })

  const leader = { userId: 'u1', name: 'Budi Santoso', positionName: 'Kepala' }

  it('puts the real leaders in place of the sample ones, without a drawn face', async () => {
    const wrapper = await mountLoaded(LandingPeopleSection, {
      leadership: [leader],
    })
    const first = wrapper.get('.person')

    expect(first.text()).toContain('Budi Santoso')
    expect(first.find('img').exists()).toBe(false)
    expect(first.get('.person-initials').text()).toBe('BS')
    expect(wrapper.text()).not.toContain('Nama kepala madrasah')
  })

  it('filters by group and opens one message at a time', async () => {
    const wrapper = await mountLoaded(LandingPeopleSection, {
      leadership: [],
    })

    await buttonNamed(wrapper, 'Pimpinan').trigger('click')
    const people = wrapper.findAll('.person')
    expect(people).toHaveLength(2)
    await people[0]?.trigger('click')
    await people[1]?.trigger('click')
    expect(people.map((item) => item.attributes('aria-expanded'))).toEqual([
      'false',
      'true',
    ])
  })
})

const ACADEMIC = {
  academicYear: { name: '2026/2027' },
  curricula: [],
  primaryCurriculumName: null,
  classroomCount: 1,
  classrooms: ['VII A'],
  subjectCount: 2,
  extracurriculars: [],
  grades: [
    {
      id: 'g7',
      name: 'Kelas VII',
      level: 7,
      curriculumName: null,
      subjectGroups: [
        {
          label: null,
          subjects: [
            { code: 'MTK', name: 'Matematika' },
            { code: 'IPA', name: 'Ilmu Pengetahuan Alam' },
          ],
        },
      ],
    },
  ],
}

describe('clubs, places and trophies', () => {
  it('uses the clubs of the school and offers only choices that some club fits', async () => {
    const wrapper = mount(LandingClubsSection, {
      props: {
        extracurriculars: [
          { id: '1', name: 'Futsal', description: null },
          { id: '2', name: 'Kaligrafi', description: null },
        ],
      },
    })

    expect(wrapper.text()).not.toContain('Contoh')
    expect(
      wrapper.findAll('.clubs-choices button').map((item) => item.text()),
    ).toEqual(['Olahraga', 'Seni', "Al-Qur'an"])
    await buttonNamed(wrapper, 'Olahraga').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toBe(
      '1 ekskul cocok dengan pilihan ini.',
    )
    await wrapper.setProps({
      extracurriculars: [{ id: '1', name: 'Futsal', description: null }],
    })
    expect(wrapper.find('.clubs-choices').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Pilih minat')
    expect(wrapper.findAll('.club')).toHaveLength(1)
  })

  it('opens the rest of the clubs, goes to the first new one and closes again', async () => {
    const wrapper = mount(LandingClubsSection, {
      attachTo: document.body,
      props: { extracurriculars: [] },
    })
    const more = wrapper.get('.clubs-more')
    expect(more.text()).toBe('Tampilkan semua (6 lagi)')
    await more.trigger('click')
    await flushPromises()
    expect(more.attributes('aria-expanded')).toBe('true')
    expect(document.activeElement).toBe(wrapper.findAll('.club')[4]?.element)
    await more.trigger('click')
    expect(more.text()).toBe('Tampilkan semua (6 lagi)')
    await buttonNamed(wrapper, 'Sains').trigger('click')
    expect(wrapper.find('.clubs-more').exists()).toBe(false)
    wrapper.unmount()
  })

  it.each([
    [0, 0, ''],
    [1, 1, ''],
    [3, 3, ''],
    [4, 4, ''],
    [8, 8, ''],
    [11, 8, 'Tampilkan semua (3 lagi)'],
  ])('of %i clubs in four columns shows %i', async (count, shown, more) => {
    vi.spyOn(window, 'getComputedStyle').mockReturnValue({
      gridTemplateColumns: '300px 300px 300px 300px',
    } as CSSStyleDeclaration)
    const wrapper = mount(LandingClubsSection, {
      props: {
        extracurriculars: [
          { id: 'other', name: 'Kaligrafi', description: null },
          ...Array.from({ length: count }, (_, place) => ({
            id: `${place}`,
            name: `Futsal ${place}`,
            description: null,
          })),
        ],
      },
    })
    await flushPromises()
    const sport = wrapper
      .findAll('.clubs-choices button')
      .find((choice) => choice.text() === 'Olahraga')
    await sport?.trigger('click')
    const names = wrapper.findAll('.club-name').map((name) => name.text())
    expect(names.filter((name) => name.startsWith('Futsal'))).toHaveLength(
      shown,
    )
    const button = wrapper.find('.clubs-more')
    expect(button.exists() ? button.text() : '').toBe(more)
    vi.restoreAllMocks()
  })

  it('names the subjects of a grade without codes and finds one by its name', async () => {
    const wrapper = mount(LandingCurriculumSection, {
      props: { academic: ACADEMIC, loading: false, error: false },
    })

    expect(wrapper.text()).not.toMatch(/VII A|MTK/)
    expect(wrapper.get('.subject-groups').text()).toContain('Umum')
    await wrapper.get('input').setValue('matem')
    expect(wrapper.findAll('.subject-list li').map((it) => it.text())).toEqual([
      'Matematika',
    ])
  })

  it('opens a place from the illustrated map, each one by its name', async () => {
    const wrapper = mount(LandingFacilitiesSection)

    const pin = wrapper.get('.campus-pin[aria-label="Kantin"]')
    expect(pin.get('img').attributes('src')).toBe(canteenDrawing)
    await pin.trigger('click')
    expect(wrapper.get('.campus-name').text()).toBe('Kantin')
    expect(wrapper.findAll('.campus-pin')).toHaveLength(8)
    await wrapper.get('.campus-pin[aria-label="Perpustakaan"]').trigger('click')
    expect(wrapper.get('.campus-name').text()).toBe('Perpustakaan')
    expect(wrapper.findAll('.campus-pin[aria-pressed="true"]')).toHaveLength(1)
  })
})
