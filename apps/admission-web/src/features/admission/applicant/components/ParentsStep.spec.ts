// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import type { Component } from 'vue'
import { reactive, ref } from 'vue'
import { expect, it, vi } from 'vitest'
import { blankParent } from '../domain/formMappers'
import type { ParentForm } from '../types'
import ParentAddresses from './ParentAddresses.vue'
import ParentsStep from './ParentsStep.vue'

vi.mock('../../shared/composables/useFormOptions', () => ({
  useFormOptions: () => ({ data: ref({ parentLifeStatuses: [] }) }),
}))

vi.mock('../../shared/composables/useRegionOptions', () => ({
  useProvinces: () => ({ data: ref([]), isLoading: ref(false) }),
  useRegionChildren: () => ({ data: ref([]), isLoading: ref(false) }),
}))

const parentsWith = (fields: Partial<ParentForm>) =>
  reactive<ParentForm[]>([
    blankParent('FATHER', true),
    { ...blankParent('MOTHER'), sameAddressAsStudent: false, ...fields },
  ])

it.each<[string, Component, keyof ParentForm]>([
  ['ParentsStep', ParentsStep, 'name'],
  ['ParentAddresses', ParentAddresses, 'street'],
])(
  '%s takes over saved parents once and writes what is typed to them',
  async (_name, component, field) => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined)
    const saved = parentsWith({ [field]: 'Tersimpan' })
    const wrapper = mount(component, {
      props: {
        modelValue: parentsWith({}),
        editable: true,
        guardianRelation: 'FATHER',
        onChooseGuardian: () => undefined,
      },
    })
    await wrapper.setProps({ modelValue: saved })
    await flushPromises()
    const input = wrapper.find<HTMLInputElement>(
      `input[name="parents[1].${field}"]`,
    )
    expect(input.element.value).toBe('Tersimpan')
    await input.setValue('Diketik')
    await flushPromises()

    expect(saved[1]?.[field]).toBe('Diketik')
    expect(warn.mock.calls.flat().join(' ')).not.toContain(
      'Maximum recursive updates',
    )
  },
)
