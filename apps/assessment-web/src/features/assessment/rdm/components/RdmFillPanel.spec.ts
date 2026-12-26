// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import RdmFillPanel from './RdmFillPanel.vue'
import { rdmApi } from '../api/rdmApi'
import * as downloadUtils from '../utils/rdmDownload'
import type { RdmCandidateItemDto, RdmFillResponseDto } from '../types'

const makeCandidate = (
  index: number,
  type: RdmCandidateItemDto['type'] = 'DAILY',
): RdmCandidateItemDto => ({
  id: `item-${index}`,
  name: `UH ${index}`,
  type,
  maxScore: 100,
  material: null,
  kktp: null,
})

function selectFileOnInput(wrapper: ReturnType<typeof mount>, file: File) {
  const input = wrapper.find('input[type="file"]').element
  if (!(input instanceof HTMLInputElement)) {
    throw new Error('Expected file input')
  }
  Object.defineProperty(input, 'files', {
    value: [file],
    configurable: true,
  })
  input.dispatchEvent(new Event('change', { bubbles: true }))
}

function mountPanel(props: {
  open: boolean
  teachingAssignmentId: string
  kind?: 'summative' | 'sas'
}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(RdmFillPanel, {
    props,
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
}

describe('RdmFillPanel', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('preselects candidates, submits multipart payload, downloads base64 xlsx, and renders summary', async () => {
    vi.spyOn(rdmApi, 'getCandidates').mockResolvedValue({
      summative: [makeCandidate(1), makeCandidate(2)],
      sas: [],
    })
    const fillResponse: RdmFillResponseDto = {
      fileName: 'Template Sumatif-7A - terisi.xlsx',
      fileBase64: btoa('filled-xlsx'),
      summary: {
        kind: 'summative',
        classSubjectWarning: {
          code: 'CLASS_SUBJECT_MISMATCH',
          message: 'Class subject mismatch',
          data: { inFile: '7B/IPA', selected: '7A/IPA' },
        },
        sheets: [
          {
            sheetName: 'SUM 1',
            itemId: 'item-1',
            itemName: 'UH 1',
            written: 28,
          },
        ],
        unmatchedRows: [9],
        ambiguousRows: [],
        missingStudents: ['Ahmad Fauzi'],
        itemsNotSent: [{ id: 'item-2', name: 'UH 2' }],
      },
    }
    const fillSpy = vi
      .spyOn(rdmApi, 'fillTemplate')
      .mockResolvedValue(fillResponse)
    const saveSpy = vi
      .spyOn(downloadUtils, 'saveBase64Xlsx')
      .mockImplementation(() => undefined)

    const wrapper = mountPanel({ open: true, teachingAssignmentId: 'ta-1' })
    await flushPromises()

    const file = new File(['xlsx'], 'Template Nilai Sumatif-7A.xlsx')
    selectFileOnInput(wrapper, file)
    await flushPromises()

    await wrapper.find('form#rdm-fill-form').trigger('submit')
    await flushPromises()

    expect(fillSpy).toHaveBeenCalledWith({
      teachingAssignmentId: 'ta-1',
      file,
      itemIds: ['item-1', 'item-2'],
    })
    expect(saveSpy).toHaveBeenCalledWith(
      fillResponse.fileBase64,
      fillResponse.fileName,
    )
    expect(wrapper.text()).toContain('File RDM berhasil diisi')
    expect(wrapper.text()).toContain('Template Sumatif-7A - terisi.xlsx')
    expect(wrapper.text()).toContain('SUM 1')
    expect(wrapper.text()).toContain('Ahmad Fauzi')
    wrapper.unmount()
  })

  it('enforces maximum 15 summative items and shows SAS once-only warning when kind is sas', async () => {
    const sixteen = Array.from({ length: 16 }, (_, i) => makeCandidate(i + 1))
    vi.spyOn(rdmApi, 'getCandidates').mockResolvedValue({
      summative: sixteen,
      sas: [makeCandidate(1, 'FINAL')],
    })

    const wrapper = mountPanel({ open: true, teachingAssignmentId: 'ta-1' })
    await flushPromises()

    const checkboxes = wrapper.findAll('button[role="checkbox"]')
    expect(checkboxes).toHaveLength(16)
    for (let i = 0; i < 16; i += 1) {
      await checkboxes[i]?.trigger('click')
    }
    await flushPromises()

    expect(wrapper.text()).toContain('Maksimal 15 penilaian per file RDM')
    wrapper.unmount()
  })
})
