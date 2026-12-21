// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import ExamTokenCard from './ExamTokenCard.vue'

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const button = defineComponent({
  props: { disabled: Boolean, type: String },
  template:
    '<button :disabled="disabled" :type="type || \'button\'"><slot /></button>',
})
const input = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<input :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})

const stubs = {
  Card: passthrough,
  CardHeader: passthrough,
  CardTitle: passthrough,
  CardContent: passthrough,
  Alert: passthrough,
  AlertDescription: passthrough,
  Skeleton: passthrough,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  Input: input,
  Button: button,
}

const exam = {
  id: 'sch1',
  title: 'ASAS IPA',
  subjectName: 'IPA',
  durationMinutes: 90,
  startsAt: '2026-12-19T01:00:00Z',
  endsAt: '2026-12-19T03:00:00Z',
  status: 'OPEN',
}

async function submitForm(host: ReturnType<typeof mount>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('ExamTokenCard', () => {
  it('shows validation error when token is blank and emits trimmed code when filled', async () => {
    const wrapper = mount(ExamTokenCard, {
      props: {
        exam: exam as never,
        loading: false,
        submitting: false,
        error: null,
        resumeSessionId: null,
        sebRequired: false,
      },
      global: { stubs },
    })

    await submitForm(wrapper)
    expect(wrapper.emitted('start')).toBeUndefined()
    expect(wrapper.text()).toContain('Token ujian wajib diisi')

    await wrapper.find('input').setValue(' ABC123 ')
    await submitForm(wrapper)
    expect(wrapper.emitted('start')).toEqual([['ABC123']])
    wrapper.unmount()
  })
})
