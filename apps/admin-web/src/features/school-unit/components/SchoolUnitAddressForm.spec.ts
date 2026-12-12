// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { EMPTY_ADDRESS } from '../constants'
import SchoolUnitAddressForm from './SchoolUnitAddressForm.vue'

describe('SchoolUnitAddressForm', () => {
  it('rejects setting latitude without longitude and emits valid address with rt/rw/country defaults', async () => {
    const wrapper = mount(SchoolUnitAddressForm, {
      props: {
        address: {
          ...EMPTY_ADDRESS,
          street: 'Jl. Madrasah No. 1',
          village: 'Ciparay',
          district: 'Ciparay',
          city: 'Kab. Bandung',
          province: 'Jawa Barat',
          country: 'Indonesia',
          postalCode: '40381',
          latitude: -6.9175,
          longitude: null,
        },
        formError: null,
        isSaving: false,
      },
    })

    await wrapper.get('[data-testid="save-address-button"]').trigger('click')
    await flushPromises()

    expect(wrapper.emitted('save')).toBeUndefined()
    expect(wrapper.text()).toContain(
      'Isi Latitude dan Longitude bersama-sama, atau kosongkan keduanya.',
    )

    const inputs = wrapper.findAll('input')
    await inputs[inputs.length - 1].setValue('107.6191')
    await wrapper.get('[data-testid="save-address-button"]').trigger('click')
    await flushPromises()

    const emitted = wrapper.emitted('save')
    expect(emitted).toHaveLength(1)
    expect(emitted?.[0]?.[0]).toMatchObject({
      street: 'Jl. Madrasah No. 1',
      rt: '',
      rw: '',
      country: 'Indonesia',
      latitude: -6.9175,
      longitude: 107.6191,
    })
  })

  it('treats whitespace-only latitude and longitude inputs as null rather than 0', async () => {
    const wrapper = mount(SchoolUnitAddressForm, {
      props: {
        address: {
          ...EMPTY_ADDRESS,
          street: 'Jl. Madrasah No. 1',
          village: 'Ciparay',
          district: 'Ciparay',
          city: 'Kab. Bandung',
          province: 'Jawa Barat',
          country: 'Indonesia',
          postalCode: '40381',
          latitude: null,
          longitude: null,
        },
        formError: null,
        isSaving: false,
      },
    })

    const inputs = wrapper.findAll('input')
    await inputs[inputs.length - 2].setValue('   ')
    await inputs[inputs.length - 1].setValue('   ')
    await wrapper.get('[data-testid="save-address-button"]').trigger('click')
    await flushPromises()

    const emitted = wrapper.emitted('save')
    expect(emitted).toHaveLength(1)
    expect(emitted?.[0]?.[0]).toMatchObject({
      latitude: null,
      longitude: null,
    })
  })
})
