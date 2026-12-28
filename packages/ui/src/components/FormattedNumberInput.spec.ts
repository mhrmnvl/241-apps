// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import FormattedNumberInput from './FormattedNumberInput.vue'

function field(modelValue: number) {
  const wrapper = mount(FormattedNumberInput, {
    props: { modelValue, prefix: 'Rp ', thousands: true, numeric: true },
    attachTo: document.body,
  })
  return wrapper.get('input').element
}

afterEach(() => {
  document.body.innerHTML = ''
})

describe('FormattedNumberInput', () => {
  it('keeps the whole amount selected when the field gets the focus', async () => {
    const input = field(100000)
    expect(input.value).toBe('Rp 100.000')
    input.select()
    input.focus()
    await nextTick()
    expect(input.value).toBe('100.000')
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 7])
  })

  it('shows the plain amount at once, so a later selection stays', async () => {
    const input = field(100000)
    input.focus()
    input.select()
    await nextTick()
    expect([input.selectionStart, input.selectionEnd]).toEqual([0, 7])
  })
})
