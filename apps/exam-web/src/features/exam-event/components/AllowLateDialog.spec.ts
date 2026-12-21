// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import AllowLateDialog from './AllowLateDialog.vue'

const { allowLate } = vi.hoisted(() => ({ allowLate: vi.fn() }))
vi.mock('../services/examEventService', () => ({
  examEventService: { allowLate },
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
const textarea = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<textarea :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const stubs = {
  Dialog: dialog,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Alert: passthrough,
  AlertDescription: passthrough,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  Textarea: textarea,
  Button: button,
}

const target = {
  seatId: 'seat1',
  seatNumber: 1,
  studentId: 'st1',
  name: 'Ahmad',
  nis: '101',
  nisn: '00101',
  gradeName: 'VII',
  className: 'A',
  classroomId: 'c1',
  classroomName: 'VII-A',
  lateAllowed: false,
}

async function submitForm(host: ReturnType<typeof mount>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('AllowLateDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    allowLate.mockResolvedValue({ success: true, data: {} })
  })

  it('shows validation error when reason is shorter than 5 characters', async () => {
    const wrapper = mount(AllowLateDialog, {
      props: { roomId: 'r1', target },
      global: { stubs },
    })

    await wrapper.find('textarea').setValue('ok')
    await submitForm(wrapper)

    expect(allowLate).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Alasan minimal 5 karakter')
    wrapper.unmount()
  })

  it('submits valid reason, emits saved and closes', async () => {
    const wrapper = mount(AllowLateDialog, {
      props: { roomId: 'r1', target },
      global: { stubs },
    })

    await wrapper.find('textarea').setValue('Terjebak macet pagi')
    await submitForm(wrapper)

    expect(allowLate).toHaveBeenCalledWith('r1', 'st1', 'Terjebak macet pagi')
    expect(wrapper.emitted('saved')).toHaveLength(1)
    expect(wrapper.emitted('close')).toHaveLength(1)
    wrapper.unmount()
  })
})
