// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { afterEach, describe, expect, it, vi } from 'vitest'
import assessmentErrors from '@mts241alikhlash/web-shared/errors/assessment.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import { rdmApi } from '../api/rdmApi'
import type { RdmImportPreviewDto } from '../types'
import RdmImportPanel from './RdmImportPanel.vue'

addErrorSentences(assessmentErrors)

const preview = (
  refusedRows: RdmImportPreviewDto['refusedRows'],
): RdmImportPreviewDto => ({
  sheets: [
    {
      sheetName: 'SUM 1',
      name: 'UH 1',
      material: null,
      action: 'update',
      itemId: 'item-1',
      scoresToWrite: 3,
      unchanged: 0,
    },
  ],
  unmatchedRows: [],
  invalidValues: [],
  refusedRows,
})

async function openWith(result: RdmImportPreviewDto) {
  vi.spyOn(rdmApi, 'previewImport').mockResolvedValue(result)
  const wrapper = mount(RdmImportPanel, {
    props: { open: true, teachingAssignmentId: 'ta-1' },
    attachTo: document.body,
    global: { plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]] },
  })
  const input = wrapper.find('input[type="file"]')
  Object.defineProperty(input.element, 'files', {
    value: [new File(['xlsx'], 'nilai.xlsx')],
  })
  await input.trigger('change')
  await flushPromises()
  const confirm = wrapper
    .findAll('button')
    .find((button) => button.text().startsWith('Mulai Impor'))
  return { wrapper, confirm: confirm! }
}

describe('RdmImportPanel', () => {
  afterEach(() => {
    vi.restoreAllMocks()
    document.body.innerHTML = ''
  })

  it('names the refused rows and holds the import back', async () => {
    const refusal = {
      code: 'SCORE_PROTECTED',
      message: 'Score protected',
      data: {},
    }
    const { wrapper, confirm } = await openWith(
      preview([
        { sheetName: 'SUM 1', row: 7, refusal },
        { sheetName: 'SUM 1', row: 9, refusal },
      ]),
    )
    expect(wrapper.text()).toContain('SUM 1 baris 7, SUM 1 baris 9')
    expect(wrapper.text()).toContain('sudah dikoreksi atau berasal dari ujian')
    expect(confirm.attributes('disabled')).toBeDefined()
  })

  it('allows the import when no row is refused', async () => {
    const { confirm } = await openWith(preview([]))
    expect(confirm.attributes('disabled')).toBeUndefined()
  })
})
