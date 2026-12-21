// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { floatingFieldWrap } from '@/test/floatingFieldWrap'
import AdjustKeyDialog from './AdjustKeyDialog.vue'

const { adjustItemKey, loadPackage } = vi.hoisted(() => ({
  adjustItemKey: vi.fn(),
  loadPackage: vi.fn(),
}))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { adjustItemKey, loadPackage },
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
const textArea = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<textarea :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const select = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template: '<select :value="modelValue"><slot /></select>',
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
  Textarea: textArea,
  Select: select,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: passthrough,
}

const item = {
  questionId: 'q1',
  questionVersion: 1,
  position: 10,
  type: 'MULTIPLE_CHOICE' as const,
  marker: 'NEW' as const,
  summary: 'Ibu kota Indonesia',
  points: 5,
}

const open = () =>
  mount(AdjustKeyDialog, {
    props: { open: true, packageId: 'p1', item },
    global: { stubs },
  })

async function submitForm(host: ReturnType<typeof open>) {
  await host.find('form').trigger('submit')
  await flushPromises()
  await new Promise((resolve) => setTimeout(resolve, 20))
  await flushPromises()
}

describe('AdjustKeyDialog', () => {
  beforeEach(() => vi.clearAllMocks())

  it('shows validation error on submit without a 5-character reason', async () => {
    const wrapper = open()

    await submitForm(wrapper)

    expect(adjustItemKey).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Alasan minimal 5 karakter')
    wrapper.unmount()
  })

  it('marks the question as a bonus for everyone', async () => {
    adjustItemKey.mockResolvedValue({
      success: true,
      data: { rescoredSessions: 3 },
    })
    const wrapper = open()
    await wrapper.find('textarea').setValue('Kunci soal keliru')

    await submitForm(wrapper)

    expect(adjustItemKey).toHaveBeenCalledWith('p1', 'q1', {
      resolution: 'BONUS_ALL',
      overrideContent: undefined,
      reason: 'Kunci soal keliru',
    })
    expect(wrapper.emitted('adjusted')?.[0]).toEqual([3])
    wrapper.unmount()
  })

  it('builds a boolean override for a true/false item', async () => {
    adjustItemKey.mockResolvedValue({
      success: true,
      data: { rescoredSessions: 1 },
    })
    const wrapper = mount(AdjustKeyDialog, {
      props: {
        open: true,
        packageId: 'p1',
        item: { ...item, type: 'TRUE_FALSE' },
      },
      global: { stubs },
    })
    await wrapper.findAll('textarea')[0].setValue('Kunci benar salah keliru')

    await submitForm(wrapper)

    expect(adjustItemKey).toHaveBeenCalledWith('p1', 'q1', {
      resolution: 'BONUS_ALL',
      overrideContent: undefined,
      reason: 'Kunci benar salah keliru',
    })
    wrapper.unmount()
  })

  it('shows the server refusal and stays open', async () => {
    adjustItemKey.mockResolvedValue({
      success: false,
      error: 'Soal tidak ada di paket ini',
    })
    const wrapper = open()
    await wrapper.find('textarea').setValue('Ralat kunci nomor 10')

    await submitForm(wrapper)

    expect(wrapper.text()).toContain('Soal tidak ada di paket ini')
    expect(wrapper.emitted('adjusted')).toBeUndefined()
    wrapper.unmount()
  })

  it('loads package items and lets the user adjust a selected question when opened from grading', async () => {
    loadPackage.mockResolvedValue({
      id: 'p1',
      items: [item],
    })
    adjustItemKey.mockResolvedValue({
      success: true,
      data: { rescoredSessions: 4 },
    })
    const wrapper = mount(AdjustKeyDialog, {
      props: { open: true, packageId: 'p1', title: 'Akidah Akhlak · VII-A' },
      global: { stubs },
    })
    await flushPromises()

    expect(loadPackage).toHaveBeenCalledWith('p1')
    expect(wrapper.text()).toContain('Akidah Akhlak · VII-A')

    await wrapper.find('textarea').setValue('Kunci soal salah cetak')
    await submitForm(wrapper)

    expect(adjustItemKey).toHaveBeenCalledWith('p1', 'q1', {
      resolution: 'BONUS_ALL',
      overrideContent: undefined,
      reason: 'Kunci soal salah cetak',
    })
    expect(wrapper.emitted('adjusted')?.[0]).toEqual([4])
    wrapper.unmount()
  })
})
