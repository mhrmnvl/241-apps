// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { blankAddress, blankParent } from '../domain/formMappers'
import AddressStep from './AddressStep.vue'

vi.mock('../../shared/composables/useFormOptions', () => ({
  useFormOptions: () => ({
    data: ref({
      parentLifeStatuses: [{ id: 'ls-alive', name: 'Masih hidup' }],
      studentResidences: [{ id: 'res-1', name: 'Bersama Orang Tua' }],
      travelDistances: [{ id: 'dist-1', name: '< 1 km' }],
      travelTimes: [{ id: 'time-1', name: '< 15 menit' }],
      transportations: [{ id: 'trans-1', name: 'Jalan kaki' }],
    }),
  }),
}))

vi.mock('../../shared/composables/useRegionOptions', () => ({
  useProvinces: () => ({ data: ref([]), isLoading: ref(false) }),
  useRegionChildren: () => ({ data: ref([]), isLoading: ref(false) }),
}))

describe('AddressStep', () => {
  it('marks Kode Pos as required and fails validation when postalCode is missing', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const address = ref({
      ...blankAddress(),
      street: 'Jl. Pesantren No. 1',
      rt: '01',
      rw: '02',
      postalCode: '',
      provinceCode: '32',
      regencyCode: '3204',
      districtCode: '320401',
      villageCode: '3204012001',
      studentResidenceId: 'res-1',
      travelDistanceId: 'dist-1',
      travelTimeId: 'time-1',
      transportationId: 'trans-1',
    })
    const parents = ref([
      {
        ...blankParent('FATHER', true),
        name: 'Ahmad',
        lifeStatusId: 'ls-alive',
      },
    ])

    const Host = defineComponent({
      components: { AddressStep },
      setup() {
        const stepRef = ref<{
          validate: () => Promise<{ valid: boolean }>
        } | null>(null)
        return { address, parents, stepRef }
      },
      template:
        '<AddressStep ref="stepRef" v-model="address" v-model:parents="parents" :editable="true" />',
    })

    const wrapper = mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Kode Pos')
    const result = await wrapper.vm.stepRef?.validate()
    expect(result?.valid).toBe(false)
  })
})
