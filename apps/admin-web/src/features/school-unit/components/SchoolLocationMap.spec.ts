// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'

const leafletMocks = vi.hoisted(() => {
  const remove = vi.fn()
  const invalidateSize = vi.fn()
  const setView = vi.fn()
  const getZoom = vi.fn(() => 16)
  const setLatLng = vi.fn()
  const bindTooltip = vi.fn()
  const addTo = vi.fn()
  const markerObj = { addTo, bindTooltip, setLatLng }
  addTo.mockReturnValue(markerObj)
  const tileLayerObj = { addTo: vi.fn() }
  const mapObj = { remove, invalidateSize, setView, getZoom }
  return {
    map: vi.fn(() => mapObj),
    tileLayer: vi.fn(() => tileLayerObj),
    marker: vi.fn(() => markerObj),
    divIcon: vi.fn(() => ({})),
    latLng: vi.fn((lat: number, lng: number) => ({ lat, lng })),
    remove,
    invalidateSize,
    setView,
    setLatLng,
    bindTooltip,
  }
})

vi.mock('leaflet', () => ({
  default: leafletMocks,
}))

import SchoolLocationMap from './SchoolLocationMap.vue'

describe('SchoolLocationMap', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('initializes Leaflet map, updates marker on coordinate change, and calls map.remove on unmount', async () => {
    const wrapper = mount(SchoolLocationMap, {
      props: {
        latitude: -6.9175,
        longitude: 107.6191,
        title: 'MTs Persis 241',
      },
    })

    expect(leafletMocks.map).toHaveBeenCalledTimes(1)
    expect(leafletMocks.tileLayer).toHaveBeenCalledTimes(1)
    expect(leafletMocks.marker).toHaveBeenCalledWith(
      [-6.9175, 107.6191],
      expect.any(Object),
    )
    expect(leafletMocks.bindTooltip).toHaveBeenCalledWith(
      'MTs Persis 241',
      expect.any(Object),
    )

    await wrapper.setProps({ latitude: -6.92, longitude: 107.62 })
    expect(leafletMocks.latLng).toHaveBeenCalledWith(-6.92, 107.62)
    expect(leafletMocks.setLatLng).toHaveBeenCalledTimes(1)
    expect(leafletMocks.setView).toHaveBeenCalledTimes(1)

    wrapper.unmount()
    expect(leafletMocks.remove).toHaveBeenCalledTimes(1)
  })
})
