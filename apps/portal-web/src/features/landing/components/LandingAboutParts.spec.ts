// @vitest-environment happy-dom
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { buttonNamed } from '@/test/buttonNamed'
import { mountLoaded } from '@/test/prayerCalendar'
import { landingApi } from '../api/landingApi'
import LandingFacilitiesSection from './LandingFacilitiesSection.vue'
import LandingJourneySection from './LandingJourneySection.vue'
import LandingStoriesSection from './LandingStoriesSection.vue'
import LandingVideoSection from './LandingVideoSection.vue'

enableAutoUnmount(afterEach)
beforeEach(() => vi.restoreAllMocks())

describe('organizations next to the stories', () => {
  beforeEach(() => {
    vi.spyOn(landingApi, 'getStories').mockRejectedValue(new Error('down'))
  })

  it('shows those of the school without a sign', async () => {
    const wrapper = await mountLoaded(LandingStoriesSection, {
      organizations: [{ name: 'Paguyuban wali', text: 'Bertemu tiap bulan.' }],
    })
    const names = wrapper.findAll('[data-slot="accordion-trigger"]')
    expect(names.map((name) => name.text())).toEqual(['Paguyuban wali'])
    expect(wrapper.text()).not.toContain('Contoh')
  })

  it('marks its own samples, whatever the stories do', async () => {
    const wrapper = await mountLoaded(LandingStoriesSection)
    expect(wrapper.text()).toContain('Rijaalul Ghad')
    expect(wrapper.get('.stories-groups').text()).toContain('Contoh')
  })
})

describe('the journey of the school', () => {
  const stops = (count: number) =>
    Array.from({ length: count }, (_, index) => ({
      year: `${2001 + index}`,
      title: `Tahap ${index + 1}`,
      text: 'Ceritanya.',
    }))

  it('walks over the stops of the school', async () => {
    const wrapper = mount(LandingJourneySection, {
      props: { milestones: stops(2) },
    })
    expect(wrapper.text()).not.toContain('Contoh')
    expect(wrapper.findAll('.journey-stop')).toHaveLength(2)
    await buttonNamed(wrapper, 'Lanjut').trigger('click')
    expect(wrapper.get('.journey-title').text()).toBe('Tahap 2')
    expect(buttonNamed(wrapper, 'Ulangi dari awal').exists()).toBe(true)
  })

  it('has no way on from a single stop', () => {
    const wrapper = mount(LandingJourneySection, {
      props: { milestones: stops(1) },
    })
    expect(wrapper.text()).toContain('Tahap 1')
    expect(wrapper.text()).not.toContain('Ulangi')
    expect(wrapper.text()).not.toContain('Lanjut')
  })

  it('shows five samples with their sign while it is empty', () => {
    const wrapper = mount(LandingJourneySection)
    expect(wrapper.findAll('.journey-stop')).toHaveLength(5)
    expect(wrapper.text()).toContain('Contoh')
  })
})

describe('the map', () => {
  it('holds only the buildings that were filled in', async () => {
    const wrapper = mount(LandingFacilitiesSection, {
      props: {
        facilities: [
          { building: 'CANTEEN', name: 'Kantin Bu Tini', text: 'Bubur.' },
          { building: 'LIBRARY', name: 'Pojok baca', text: 'Buku cerita.' },
        ],
      },
    })
    expect(wrapper.findAll('.campus-pin').map((pin) => pin.text())).toEqual([
      'Pojok baca',
      'Kantin Bu Tini',
    ])
    expect(wrapper.get('.campus-detail').text()).toContain('Buku cerita.')
    expect(wrapper.text()).not.toContain('Contoh')
    await buttonNamed(wrapper, 'Kantin Bu Tini').trigger('click')
    expect(wrapper.get('.campus-detail').text()).toContain('Bubur.')
  })

  it('shows eight samples with their sign while it is empty', () => {
    const wrapper = mount(LandingFacilitiesSection)
    expect(wrapper.findAll('.campus-pin')).toHaveLength(8)
    expect(wrapper.text()).toContain('Contoh')
  })
})

describe('the video', () => {
  it('asks YouTube for nothing before the click', async () => {
    const wrapper = mount(LandingVideoSection, {
      props: { video: { videoId: 'aB3_-xYz901', title: 'Tur madrasah' } },
      attachTo: document.body,
    })
    expect(wrapper.html()).not.toContain('youtube')
    expect(wrapper.text()).toContain('Tur madrasah')
    await buttonNamed(wrapper, 'Putar video').trigger('click')
    const player = wrapper.get('iframe')
    expect(player.attributes('src')).toBe(
      'https://www.youtube-nocookie.com/embed/aB3_-xYz901?autoplay=1&rel=0',
    )
    expect(player.attributes('title')).toBe('Tur madrasah')
    expect(document.activeElement).toBe(player.element)
  })
})
