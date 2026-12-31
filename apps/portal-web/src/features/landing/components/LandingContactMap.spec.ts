// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import LandingContactMap from './LandingContactMap.vue'

const PLACE = { latitude: -7.1, longitude: 107.9 }

afterEach(() => vi.unstubAllGlobals())

async function mountLoadedMap(answer: () => Promise<Response>) {
  vi.stubGlobal('fetch', vi.fn(answer))
  const wrapper = mount(LandingContactMap, { props: PLACE })
  const frame = wrapper.get('iframe')
  expect(frame.classes()).not.toContain('map-iframe--ready')
  await frame.trigger('load')
  await flushPromises()
  return { wrapper, frame }
}

describe('LandingContactMap', () => {
  it('has the map from the start, fetched late and named', () => {
    const wrapper = mount(LandingContactMap, { props: PLACE })
    const frame = wrapper.get('iframe')

    expect(frame.attributes('src')).toContain(
      'openstreetmap.org/export/embed.html',
    )
    expect(frame.attributes('src')).toContain('marker=-7.1%2C107.9')
    expect(frame.attributes('loading')).toBe('lazy')
    expect(frame.attributes('title')).toContain('Peta lokasi')
    expect(wrapper.find('button').exists()).toBe(false)
  })

  it('is a picture that takes no focus', () => {
    const wrapper = mount(LandingContactMap, { props: PLACE })
    expect(wrapper.get('iframe').attributes('tabindex')).toBe('-1')
  })

  it('shows the map over the drawn background once it is there', async () => {
    const { frame } = await mountLoadedMap(() =>
      Promise.resolve(new Response()),
    )
    expect(frame.classes()).toContain('map-iframe--ready')
  })

  it('keeps the drawn background when the map cannot load', async () => {
    const { wrapper, frame } = await mountLoadedMap(() =>
      Promise.reject(new TypeError('Failed to fetch')),
    )
    expect(frame.classes()).not.toContain('map-iframe--ready')
    expect(wrapper.text()).toContain('Lokasi madrasah')
  })

  it('says so without coordinates', () => {
    const wrapper = mount(LandingContactMap)
    expect(wrapper.find('iframe').exists()).toBe(false)
    expect(wrapper.text()).toContain('Peta belum tersedia di sini.')
  })
})
