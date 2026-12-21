// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import ExtendRoomTimeDialog from './ExtendRoomTimeDialog.vue'

const { extendRoomTime } = vi.hoisted(() => ({
  extendRoomTime: vi.fn(),
}))
vi.mock('../services/examEventService', () => ({
  examEventService: { extendRoomTime },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialog = defineComponent({
  props: { open: Boolean },
  template: '<div v-if="open"><slot /></div>',
})
const button = defineComponent({
  props: { variant: String, disabled: Boolean, type: String, form: String },
  emits: ['click'],
  template:
    '<button :type="type || \'button\'" :form="form" :disabled="disabled" @click="$emit(\'click\')"><slot /></button>',
})
const numberInput = defineComponent({
  props: { modelValue: { type: Number, default: null } },
  emits: ['update:modelValue'],
  template:
    "<input :value=\"modelValue ?? ''\" @input=\"$emit('update:modelValue', $event.target.value === '' ? null : Number($event.target.value))\" />",
})
const textArea = defineComponent({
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
  Button: button,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  FormattedNumberInput: numberInput,
  Textarea: textArea,
}

const open = () =>
  mount(ExtendRoomTimeDialog, {
    props: { open: true, roomId: 'r1', roomName: 'Ruang 01' },
    global: { stubs },
  })

async function submitForm(host: ReturnType<typeof open>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('ExtendRoomTimeDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    extendRoomTime.mockResolvedValue(true)
  })

  it('validates minutes range and reason on submit', async () => {
    const wrapper = open()

    await wrapper.find('input').setValue('150')
    await wrapper.find('textarea').setValue('ok')
    await submitForm(wrapper)

    expect(extendRoomTime).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Tambahan menit maksimal 120')
    expect(wrapper.text()).toContain('Alasan minimal 5 karakter')
    wrapper.unmount()
  })

  it('submits valid minutes and reason, emits extended and closes', async () => {
    const wrapper = open()

    await wrapper.find('input').setValue('15')
    await wrapper.find('textarea').setValue('Listrik padam sebentar')
    await submitForm(wrapper)

    expect(extendRoomTime).toHaveBeenCalledWith(
      'r1',
      15,
      'Listrik padam sebentar',
    )
    expect(wrapper.emitted('extended')).toHaveLength(1)
    expect(wrapper.emitted('update:open')?.at(-1)).toEqual([false])
    wrapper.unmount()
  })

  it('shows an error alert and stays open when the request fails', async () => {
    extendRoomTime.mockResolvedValueOnce(false)
    const wrapper = open()

    await wrapper.find('textarea').setValue('Listrik padam sebentar')
    await submitForm(wrapper)

    expect(wrapper.text()).toContain('Gagal menambah waktu ruangan.')
    expect(wrapper.emitted('extended')).toBeUndefined()
    wrapper.unmount()
  })
})
