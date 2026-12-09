// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import type { LetterCategoryWithSequence } from '../types'
import SequenceOffsetDialog from './SequenceOffsetDialog.vue'

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
}

const sampleCategory: LetterCategoryWithSequence = {
  id: '11111111-1111-4111-8111-111111111111',
  code: 'STug',
  name: 'Tugas',
  defaultLayout: 'FORMAL_LETTER',
  numberPattern: null,
  sequencePadding: 3,
  description: 'Surat perintah tugas',
  isActive: true,
  sortOrder: 11,
  sequenceYear: 2026,
  lastNumber: 22,
  createdAt: '2026-01-01T00:00:00.000Z',
  updatedAt: '2026-01-01T00:00:00.000Z',
}

describe('SequenceOffsetDialog', () => {
  it('submits updated sequence values and displays Indonesian conflict error message when errorMessage is set', async () => {
    const wrapper = mount(SequenceOffsetDialog, {
      props: {
        open: true,
        category: sampleCategory,
        initialYear: 2026,
        submitting: false,
        errorMessage: null,
      },
      global: {
        stubs,
      },
    })
    await flushPromises()

    const yearInput = wrapper.get('[data-testid="sequence-year-input"]')
    const lastNumberInput = wrapper.get(
      '[data-testid="sequence-last-number-input"]',
    )
    await yearInput.setValue('2026')
    await lastNumberInput.setValue('5')

    await wrapper.get('form').trigger('submit')
    await flushPromises()

    expect(wrapper.emitted('submit')).toEqual([
      [
        {
          categoryId: sampleCategory.id,
          year: 2026,
          lastNumber: 5,
        },
      ],
    ])

    await wrapper.setProps({
      errorMessage:
        'Nomor urut tidak boleh lebih kecil dari nomor surat yang sudah digunakan.',
    })
    await flushPromises()

    const alert = wrapper.get('[role="alert"]')
    expect(alert.text()).toContain('tidak boleh lebih kecil')
    wrapper.unmount()
  })
})
