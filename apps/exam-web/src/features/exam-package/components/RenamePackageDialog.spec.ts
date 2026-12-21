// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import RenamePackageDialog from './RenamePackageDialog.vue'

const { rename } = vi.hoisted(() => ({ rename: vi.fn() }))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { rename },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialog = defineComponent({
  props: { open: Boolean },
  template: '<div v-if="open"><slot /></div>',
})
const button = defineComponent({
  props: { variant: String, disabled: Boolean, type: String, form: String },
  template:
    '<button :disabled="disabled" :type="type || \'button\'" :form="form"><slot /></button>',
})
const textInput = defineComponent({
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
  Alert: passthrough,
  AlertDescription: passthrough,
  Button: button,
  FloatingField: floatingFieldWrap,
  FormControl: passthrough,
  Input: textInput,
}

const open = () =>
  mount(RenamePackageDialog, {
    props: { open: true, packageId: 'p1', title: 'ASAS' },
    global: { stubs },
  })

async function submitForm(host: ReturnType<typeof open>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('RenamePackageDialog', () => {
  beforeEach(() => vi.clearAllMocks())

  it('starts from the current title', () => {
    const wrapper = open()

    expect((wrapper.find('input').element as HTMLInputElement).value).toBe(
      'ASAS',
    )
    wrapper.unmount()
  })

  it('renames and closes', async () => {
    rename.mockResolvedValue({ success: true, data: { id: 'p1' } })
    const wrapper = open()
    await wrapper.find('input').setValue('  ASAS Genap ')

    await submitForm(wrapper)

    expect(rename).toHaveBeenCalledWith('p1', 'ASAS Genap')
    expect(wrapper.emitted('renamed')).toHaveLength(1)
    expect(wrapper.emitted('update:open')?.at(-1)).toEqual([false])
    wrapper.unmount()
  })

  it('shows validation error on blank title without calling the server', async () => {
    const wrapper = open()
    await wrapper.find('input').setValue(' ')

    await submitForm(wrapper)

    expect(rename).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Judul wajib diisi')
    wrapper.unmount()
  })

  it('shows the server message and stays open when refused', async () => {
    rename.mockResolvedValue({
      success: false,
      error: 'Paket berstatus LOCKED dan tidak bisa diubah',
    })
    const wrapper = open()
    await wrapper.find('input').setValue('Baru')

    await submitForm(wrapper)

    expect(wrapper.text()).toContain('Paket berstatus LOCKED')
    expect(wrapper.emitted('renamed')).toBeUndefined()
    wrapper.unmount()
  })
})
