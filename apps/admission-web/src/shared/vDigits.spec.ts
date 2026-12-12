// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { vDigits } from './vDigits'

function mountInput(phone = false) {
  return mount(
    defineComponent({
      directives: { digits: vDigits },
      setup: () => ({ value: ref('') }),
      template: phone
        ? '<input v-model="value" v-digits.phone />'
        : '<input v-model="value" v-digits />',
    }),
  )
}

describe('vDigits directive', () => {
  it('strips non-digit characters on input', async () => {
    const wrapper = mountInput(false)
    const input = wrapper.get('input')
    await input.setValue('12ab34!56')
    expect((input.element as HTMLInputElement).value).toBe('123456')
    wrapper.unmount()
  })

  it('prevents non-digit beforeinput and pastes only digits', () => {
    const wrapper = mountInput(false)
    const el = wrapper.get('input').element as HTMLInputElement

    const letter = new InputEvent('beforeinput', {
      data: 'a',
      inputType: 'insertText',
      cancelable: true,
    })
    el.dispatchEvent(letter)
    expect(letter.defaultPrevented).toBe(true)

    const paste = new InputEvent('beforeinput', {
      data: '08ab12',
      inputType: 'insertFromPaste',
      cancelable: true,
    })
    el.dispatchEvent(paste)
    expect(paste.defaultPrevented).toBe(true)
    expect(el.value).toBe('0812')
    wrapper.unmount()
  })

  it('allows plus, spaces, and hyphens with the phone modifier', async () => {
    const wrapper = mountInput(true)
    const input = wrapper.get('input')
    await input.setValue('+62 812-34x56')
    expect((input.element as HTMLInputElement).value).toBe('+62 812-3456')
    wrapper.unmount()
  })
})
