// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { Slider } from '@mts241alikhlash/ui/slider'
import { nextTick } from 'vue'
import { buttonNamed } from '@/test/buttonNamed'
import type { SchoolProfileAbout } from '../types'
import canteenDrawing from '../assets/coretan-campus-canteen.svg'
import LandingAchievementsSection from './LandingAchievementsSection.vue'
import LandingClubsSection from './LandingClubsSection.vue'
import LandingDaySection from './LandingDaySection.vue'
import LandingFacilitiesSection from './LandingFacilitiesSection.vue'
import LandingPeopleSection from './LandingPeopleSection.vue'
import LandingUniformSection from './LandingUniformSection.vue'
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
  const leader = { userId: 'u1', name: 'Budi Santoso', positionName: 'Kepala' }

  it('puts the real leaders in place of the sample ones, without a drawn face', () => {
    const wrapper = mount(LandingPeopleSection, {
      props: { leadership: [leader] },
    })
    const first = wrapper.get('.person')

    expect(first.text()).toContain('Budi Santoso')
    expect(first.find('img').exists()).toBe(false)
    expect(first.get('.person-initials').text()).toBe('BS')
    expect(wrapper.text()).not.toContain('Nama kepala madrasah')
  })

  it('filters by group and opens one message at a time', async () => {
    const wrapper = mount(LandingPeopleSection, { props: { leadership: [] } })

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

describe('uniforms', () => {
  it('opens on today in school time', () => {
    vi.setSystemTime('2026-12-30T18:00:00Z')
    const wrapper = mount(LandingUniformSection)

    expect(wrapper.get('[aria-pressed="true"]').text()).toBe('Kamis')
    expect(wrapper.text()).toContain('Ini seragam untuk hari ini.')
  })

  it('opens on Monday when there is no school', async () => {
    vi.setSystemTime('2027-01-03T05:00:00Z')
    const wrapper = mount(LandingUniformSection)

    expect(wrapper.get('[aria-pressed="true"]').text()).toBe('Senin')
    expect(wrapper.text()).not.toContain('Ini seragam untuk hari ini.')
    await buttonNamed(wrapper, 'Sabtu').trigger('click')
    expect(wrapper.get('.uniform-name').text()).toBe('Olahraga')
  })
})

describe('clubs, places and trophies', () => {
  it('uses the clubs of the school and says when nothing matches', async () => {
    const wrapper = mount(LandingClubsSection, {
      props: {
        extracurriculars: [{ id: '1', name: 'Futsal', description: null }],
      },
    })

    expect(wrapper.text()).not.toContain('Contoh')
    await buttonNamed(wrapper, 'Bahasa').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toContain('Belum ada ekskul')
    await buttonNamed(wrapper, 'Olahraga').trigger('click')
    expect(wrapper.get('[role="status"]').text()).toBe(
      '1 ekskul cocok untukmu.',
    )
  })

  it('opens the same place from the illustrated map and from the list', async () => {
    const wrapper = mount(LandingFacilitiesSection)

    const pin = wrapper.get('.campus-pin[aria-label="Kantin"]')
    expect(pin.get('img').attributes('src')).toBe(canteenDrawing)
    await pin.trigger('click')
    expect(wrapper.get('.campus-name').text()).toBe('Kantin')
    await buttonNamed(wrapper, '6. Perpustakaan').trigger('click')
    expect(wrapper.get('.campus-name').text()).toBe('Perpustakaan')
    expect(wrapper.findAll('.campus-pin[aria-pressed="true"]')).toHaveLength(1)
  })

  it('keeps only the trophies of one field', async () => {
    const wrapper = mount(LandingAchievementsSection)

    expect(wrapper.findAll('.shelf-item')).toHaveLength(8)
    await buttonNamed(wrapper, 'Seni').trigger('click')
    expect(wrapper.findAll('.shelf-item')).toHaveLength(2)
  })
})
