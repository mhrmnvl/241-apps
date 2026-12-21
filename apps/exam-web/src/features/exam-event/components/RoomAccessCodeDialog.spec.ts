// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import RoomAccessCodeDialog from './RoomAccessCodeDialog.vue'

const { rotateToken } = vi.hoisted(() => ({
  rotateToken: vi.fn(),
}))
vi.mock('../services/examEventService', () => ({
  examEventService: { rotateToken },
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
  Textarea: textArea,
}

const open = () =>
  mount(RoomAccessCodeDialog, {
    props: { open: true, roomId: 'r1', roomName: 'Ruang 01' },
    global: { stubs },
  })

async function submitForm(host: ReturnType<typeof open>, reason?: string) {
  if (reason !== undefined) {
    await host.find('textarea').setValue(reason)
  }
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('RoomAccessCodeDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    rotateToken.mockResolvedValue({
      success: true,
      data: {
        accessCode: 'NEW999',
        rotation: 5,
        expiresAt: '2026-11-02T01:20:00.000Z',
      },
    })
  })

  it('shows validation error on submit when reason is under 5 characters', async () => {
    const wrapper = open()

    expect(wrapper.text()).not.toContain('Alasan minimal 5 karakter')
    expect(wrapper.text()).not.toContain('Siswa yang sedang mengetik token')

    await submitForm(wrapper, 'ok')

    expect(rotateToken).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Alasan minimal 5 karakter')
    wrapper.unmount()
  })

  it('rotates the token in one step, emits rotated and closes', async () => {
    const wrapper = open()
    await submitForm(wrapper, 'Token bocor ke siswa lain')

    expect(rotateToken).toHaveBeenCalledWith('r1', 'Token bocor ke siswa lain')
    expect(wrapper.emitted('rotated')?.[0]?.[0]).toEqual(
      expect.objectContaining({ accessCode: 'NEW999' }),
    )
    expect(wrapper.emitted('update:open')?.at(-1)).toEqual([false])
    wrapper.unmount()
  })

  it('shows the server error and stays open when rotation fails', async () => {
    rotateToken.mockResolvedValueOnce({
      success: false,
      error: 'Gagal memutar token.',
    })
    const wrapper = open()
    await submitForm(wrapper, 'Token bocor ke siswa lain')

    expect(wrapper.text()).toContain('Gagal memutar token.')
    expect(wrapper.emitted('rotated')).toBeUndefined()
    wrapper.unmount()
  })
})
