// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { Select } from '@mts241alikhlash/ui/select'
import SelectFilter from './SelectFilter.vue'

const years = [
  { value: '', label: 'Semua Tahun Ajaran' },
  { value: 'y1', label: '2025/2026' },
]

const mountFilter = (modelValue: string, options = years) =>
  mount(SelectFilter, {
    props: { label: 'Tahun Ajaran', options, modelValue },
  })

describe('SelectFilter', () => {
  it('names the control with its label', () => {
    const w = mountFilter('y1')
    expect(w.get('label').attributes('for')).toBe(
      w.get('[role="combobox"]').attributes('id'),
    )
  })

  it('offers the empty value as a real choice', () => {
    const w = mountFilter('')
    const select = w.getComponent(Select)
    expect(select.props('modelValue')).toBeTruthy()

    select.vm.$emit('update:modelValue', 'y1')
    select.vm.$emit('update:modelValue', select.props('modelValue'))
    expect(w.emitted('update:modelValue')).toEqual([['y1'], ['']])
  })

  it('stays empty when no option stands for the empty value', () => {
    const w = mountFilter('', [{ value: 's1', label: 'Ganjil' }])
    expect(w.getComponent(Select).props('modelValue')).toBe('')
  })
})
