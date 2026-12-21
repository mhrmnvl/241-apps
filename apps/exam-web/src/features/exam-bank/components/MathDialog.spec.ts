// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import MathDialog from './MathDialog.vue'
import MathPreview from './MathPreview.vue'

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { disabled: Boolean, type: String, form: String },
  template:
    '<button :disabled="disabled" :type="type || \'button\'" :form="form"><slot /></button>',
})
const textarea = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<textarea :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const stubs = {
  Dialog: passthrough,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  Textarea: textarea,
  Button: button,
}

function mountDialog(initial = '') {
  return mount(MathDialog, {
    props: { open: true, initial, editing: false },
    global: { stubs },
  })
}

async function submitForm(host: ReturnType<typeof mountDialog>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('MathPreview', () => {
  it('renders the formula as KaTeX, and nothing for an empty one', () => {
    expect(
      mount(MathPreview, { props: { latex: '\\frac{1}{2}' } })
        .find('.katex')
        .exists(),
    ).toBe(true)
    expect(
      mount(MathPreview, { props: { latex: ' ' } })
        .find('.katex')
        .exists(),
    ).toBe(false)
  })
})

describe('MathDialog', () => {
  it('validates empty latex and hands the formula over on insert', async () => {
    const wrapper = mountDialog()

    await submitForm(wrapper)
    expect(wrapper.emitted('confirm')).toBeUndefined()
    expect(wrapper.text()).toContain('Rumus wajib diisi')

    await wrapper.get('textarea').setValue('\\frac{1}{2}')

    expect(wrapper.find('.katex').exists()).toBe(true)
    await submitForm(wrapper)
    expect(wrapper.emitted('confirm')).toEqual([['\\frac{1}{2}']])
  })

  it('starts from the formula being edited', () => {
    const wrapper = mountDialog('x^2')

    expect((wrapper.get('textarea').element as HTMLTextAreaElement).value).toBe(
      'x^2',
    )
  })
})
