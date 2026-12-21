// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import BlankBonusDialog from './BlankBonusDialog.vue'

const { grade } = vi.hoisted(() => ({ grade: vi.fn() }))
vi.mock('../api/examGradingApi', () => ({
  examGradingApi: { grade },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialog = defineComponent({
  props: { open: Boolean },
  template: '<div v-if="open"><slot /></div>',
})
const button = defineComponent({
  props: { disabled: Boolean, type: String, form: String },
  template:
    '<button :disabled="disabled" :type="type || \'button\'" :form="form"><slot /></button>',
})
const input = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<input :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const stubs = {
  Dialog: dialog,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  Input: input,
  Button: button,
}

async function submitForm(host: ReturnType<typeof mount>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('BlankBonusDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    grade.mockResolvedValue({})
  })

  it('validates empty reason and grades blank items on valid submit', async () => {
    const wrapper = mount(BlankBonusDialog, {
      props: {
        open: true,
        sessionId: 's1',
        items: [{ questionId: 'q1', points: 5 } as never],
      },
      global: { stubs },
    })

    await submitForm(wrapper)
    expect(grade).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Alasan koreksi wajib diisi')

    await wrapper.find('input').setValue('Perangkat mati mendadak')
    await submitForm(wrapper)

    expect(grade).toHaveBeenCalledWith('s1', 'q1', {
      score: 5,
      note: 'Perangkat mati mendadak',
    })
    expect(wrapper.emitted('done')).toHaveLength(1)
    wrapper.unmount()
  })
})
