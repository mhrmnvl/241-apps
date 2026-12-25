// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import AddressFields from './AddressFields.vue'

it('lifts the label off every filled address field', () => {
  const wrapper = mount(AddressFields, {
    props: {
      modelValue: {
        street: 'Jl. Merdeka 1',
        rt: '001',
        rw: '002',
        village: '',
        district: '',
        city: '',
        province: '',
        postalCode: '40123',
        country: 'Indonesia',
        provinceCode: '',
        regencyCode: '',
        districtCode: '',
        villageCode: '',
      },
    },
    global: { stubs: { RegionSelect: true } },
  })

  const fields = wrapper.findAll('.ff')
  expect(fields).toHaveLength(5)
  for (const field of fields) {
    expect(field.classes()).not.toContain('ff-empty')
  }
})
