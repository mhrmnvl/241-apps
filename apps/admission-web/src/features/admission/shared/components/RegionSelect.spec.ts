// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { createTestPlugins } from '@/test/testUtils'
import * as referenceApi from '../api/referenceApi'
import RegionSelect from './RegionSelect.vue'

const comboboxStub = {
  name: 'AppCombobox',
  props: [
    'modelValue',
    'options',
    'disabled',
    'placeholder',
    'searchPlaceholder',
  ],
  emits: ['update:modelValue'],
  template:
    '<select role="combobox" :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><option v-for="o in options" :key="o.value" :value="o.value">{{ o.label }}</option></select>',
}

describe('RegionSelect', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(referenceApi, 'getProvinces').mockResolvedValue([
      { code: '32', name: 'JAWA BARAT', level: 'PROVINCE', parentCode: null },
      { code: '31', name: 'DKI JAKARTA', level: 'PROVINCE', parentCode: null },
    ])
    vi.spyOn(referenceApi, 'getRegionChildren').mockImplementation(
      (code: string) => {
        if (code === '32') {
          return Promise.resolve([
            {
              code: '3204',
              name: 'KAB. BANDUNG',
              level: 'REGENCY',
              parentCode: '32',
            },
          ])
        }
        if (code === '3204') {
          return Promise.resolve([
            {
              code: '320410',
              name: 'CICALENGKA',
              level: 'DISTRICT',
              parentCode: '3204',
            },
          ])
        }
        if (code === '320410') {
          return Promise.resolve([
            {
              code: '3204102001',
              name: 'BABAKAN PEUTEUY',
              level: 'VILLAGE',
              parentCode: '320410',
            },
          ])
        }
        if (code === '31') {
          return Promise.resolve([
            {
              code: '3171',
              name: 'KOTA JAKARTA PUSAT',
              level: 'REGENCY',
              parentCode: '31',
            },
          ])
        }
        return Promise.resolve([])
      },
    )
  })

  it('cascades 4 Kemendagri levels through searchable AppCombobox and clears descendants on parent change', async () => {
    const model = ref({
      provinceCode: '',
      regencyCode: '',
      districtCode: '',
      villageCode: '',
    })
    const { plugins } = createTestPlugins()
    const wrapper = mount(
      defineComponent({
        components: { RegionSelect },
        setup: () => ({ model }),
        template: '<RegionSelect v-model="model" />',
      }),
      {
        global: {
          plugins,
          stubs: { AppCombobox: comboboxStub },
        },
      },
    )

    await flushPromises()
    const selects = wrapper.findAll('select[role="combobox"]')
    expect(selects).toHaveLength(4)
    expect(selects[0]?.text()).toContain('JAWA BARAT')

    await selects[0]?.setValue('32')
    await flushPromises()
    expect(model.value.provinceCode).toBe('32')
    expect(selects[1]?.text()).toContain('KAB. BANDUNG')

    await selects[1]?.setValue('3204')
    await flushPromises()
    expect(selects[2]?.text()).toContain('CICALENGKA')

    await selects[2]?.setValue('320410')
    await flushPromises()
    expect(selects[3]?.text()).toContain('BABAKAN PEUTEUY')

    await selects[3]?.setValue('3204102001')
    await flushPromises()
    expect(model.value.villageCode).toBe('3204102001')

    await selects[0]?.setValue('31')
    await flushPromises()
    expect(model.value).toEqual({
      provinceCode: '31',
      regencyCode: '',
      districtCode: '',
      villageCode: '',
    })
    expect(selects[1]?.text()).toContain('KOTA JAKARTA PUSAT')
    wrapper.unmount()
  })

  it('shows validation errors on empty levels when invalid is true', async () => {
    const { plugins } = createTestPlugins()
    const wrapper = mount(RegionSelect, {
      props: {
        modelValue: {
          provinceCode: '32',
          regencyCode: '',
          districtCode: '',
          villageCode: '',
        },
        invalid: true,
      },
      global: {
        plugins,
        stubs: { AppCombobox: comboboxStub },
      },
    })
    await flushPromises()

    expect(wrapper.text()).not.toContain('Provinsi wajib dipilih')
    expect(wrapper.text()).toContain('Kabupaten/Kota wajib dipilih')
    expect(wrapper.text()).toContain('Kecamatan wajib dipilih')
    expect(wrapper.text()).toContain('Desa/Kelurahan wajib dipilih')
    wrapper.unmount()
  })
})
