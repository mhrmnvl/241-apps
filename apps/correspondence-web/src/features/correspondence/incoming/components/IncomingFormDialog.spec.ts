// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import IncomingFormDialog from './IncomingFormDialog.vue'

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
const selectStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-model-value="modelValue"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" :disabled="disabled" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  DatePicker: datePickerStub,
}

describe('IncomingFormDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('allows saving an incoming letter with zero dispositions and optional scan file', async () => {
    const wrapper = mount(IncomingFormDialog, {
      props: {
        open: true,
        editing: null,
        canUploadFile: true,
      },
      global: { stubs },
    })
    await flushPromises()

    await wrapper
      .get('input[name="originLetterNumber"]')
      .setValue('421.3/012/DISDIK/2026')
    await wrapper
      .get('input[name="senderName"]')
      .setValue('Dinas Pendidikan Kab. Garut')
    await wrapper
      .get('input[name="subject"]')
      .setValue('Undangan Rapat Koordinasi')
    await wrapper
      .get('textarea[name="summary"]')
      .setValue('Mohon kehadiran kepala madrasah.')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    const emitted = wrapper.emitted('create')
    expect(emitted).toBeDefined()
    expect(emitted).toHaveLength(1)
    expect(emitted?.[0]?.[0]).toMatchObject({
      data: {
        originLetterNumber: '421.3/012/DISDIK/2026',
        senderName: 'Dinas Pendidikan Kab. Garut',
        subject: 'Undangan Rapat Koordinasi',
        urgency: 'NORMAL',
        summary: 'Mohon kehadiran kepala madrasah.',
      },
      file: null,
    })
    wrapper.unmount()
  })

  it('validates invalid scan upload MIME type and preserves selected file across partial upload retry', async () => {
    const wrapper = mount(IncomingFormDialog, {
      props: {
        open: true,
        editing: null,
        canUploadFile: true,
      },
      global: { stubs },
    })
    await flushPromises()

    const fileInput = wrapper.get('input[type="file"]')
    const invalidFile = new File(['abc'], 'virus.exe', {
      type: 'application/x-msdownload',
    })
    Object.defineProperty(fileInput.element, 'files', {
      value: [invalidFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    expect(toast.error).toHaveBeenCalled()

    const validPdf = new File(['%PDF-1.4'], 'surat.pdf', {
      type: 'application/pdf',
    })
    Object.defineProperty(fileInput.element, 'files', {
      value: [validPdf],
      configurable: true,
    })
    await fileInput.trigger('change')

    await wrapper
      .get('input[name="originLetterNumber"]')
      .setValue('005/UND/2026')
    await wrapper.get('input[name="senderName"]').setValue('Kemenag Garut')
    await wrapper.get('input[name="subject"]').setValue('Edaran Ujian')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.emitted('create')).toHaveLength(1)

    await wrapper.setProps({
      editing: {
        id: 'incoming-1',
        agendaYear: 2026,
        agendaNumber: 1,
        originLetterNumber: '005/UND/2026',
        letterDate: '2026-12-05',
        receivedDate: '2026-12-07',
        senderName: 'Kemenag Garut',
        subject: 'Edaran Ujian',
        urgency: 'NORMAL',
        summary: null,
        fileStorageKey: null,
        fileOriginalName: null,
        fileMimeType: null,
        fileSizeBytes: null,
        dispositionStatus: 'NONE',
        dispositions: [],
        createdById: 'user-1',
        updatedById: null,
        createdAt: '2026-12-07T00:00:00.000Z',
        updatedAt: '2026-12-07T00:00:00.000Z',
      },
      errorMessage: 'Unggah gagal, coba lagi',
    })
    await flushPromises()

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.emitted('create')).toHaveLength(1)
    const updateEmitted = wrapper.emitted('update')
    expect(updateEmitted).toHaveLength(1)
    expect(updateEmitted?.[0]?.[0]).toMatchObject({
      id: 'incoming-1',
      file: validPdf,
    })
    wrapper.unmount()
  })

  it('blocks submit when required metadata fields are empty', async () => {
    const wrapper = mount(IncomingFormDialog, {
      props: {
        open: true,
        editing: null,
        canUploadFile: true,
      },
      global: { stubs },
    })
    await flushPromises()

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.emitted('create')).toBeUndefined()
    expect(wrapper.text()).toContain('Nomor surat asal wajib diisi')
    wrapper.unmount()
  })
})
