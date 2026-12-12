// @vitest-environment happy-dom
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import DocumentsStep from './DocumentsStep.vue'

describe('DocumentsStep', () => {
  it('sorts REQUIRED before LATER before OPTIONAL and renders later due note', async () => {
    const documentTypes = [
      {
        id: 'dt-opt',
        code: 'OPT',
        name: 'Sertifikat',
        isRequired: false,
        requirement: 'OPTIONAL' as const,
        lateDueMonths: null,
        isActive: true,
        sortOrder: 3,
        dueDate: null,
      },
      {
        id: 'dt-lat',
        code: 'IJAZAH',
        name: 'Ijazah SD',
        isRequired: false,
        requirement: 'LATER' as const,
        lateDueMonths: 3,
        isActive: true,
        sortOrder: 2,
        dueDate: '2026-10-01',
      },
      {
        id: 'dt-req',
        code: 'KK',
        name: 'Kartu Keluarga',
        isRequired: true,
        requirement: 'REQUIRED' as const,
        lateDueMonths: null,
        isActive: true,
        sortOrder: 1,
        dueDate: null,
      },
    ]

    const Host = defineComponent({
      components: { TooltipProvider, DocumentsStep },
      setup() {
        return {
          documentTypes,
          onFileChange: vi.fn(),
          onClearFile: vi.fn(),
          onUpload: vi.fn().mockResolvedValue(true),
        }
      },
      template:
        '<TooltipProvider><DocumentsStep :document-types="documentTypes" :documents="[]" :document-files="{}" :uploading-doc="null" :editable="true" :on-file-change="onFileChange" :on-clear-file="onClearFile" :on-upload="onUpload" /></TooltipProvider>',
    })

    const wrapper = mount(Host)
    await flushPromises()

    const text = wrapper.text()
    expect(text.indexOf('Kartu Keluarga')).toBeLessThan(
      text.indexOf('Ijazah SD'),
    )
    expect(text.indexOf('Ijazah SD')).toBeLessThan(text.indexOf('Sertifikat'))
    expect(text).toContain('Boleh dikirim belakangan')
  })
})
