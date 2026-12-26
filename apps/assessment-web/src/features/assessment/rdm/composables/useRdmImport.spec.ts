// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { assessmentItemQueryKeys } from '../../assessment-item'
import { finalScoreKeys } from '../../final-score/queryKeys'
import { studentScoreQueryKeys } from '../../student-score'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import { useRdmImport } from './useRdmImport'

vi.mock('../api/rdmApi', () => ({
  rdmApi: {
    previewImport: vi.fn(),
    confirmImport: vi.fn(),
  },
}))

describe('useRdmImport', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(rdmApi.previewImport).mockResolvedValue({
      invalidValues: [],
      refusedRows: [],
      sheets: [],
      unmatchedRows: [],
    })
    vi.mocked(rdmApi.confirmImport).mockResolvedValue({
      itemsCreated: 1,
      itemsUpdated: 0,
      scoresWritten: 10,
    })
  })

  it('invalidates RDM, assessment items, student scores, and final scores caches after confirmImport', async () => {
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')

    let exposed: ReturnType<typeof useRdmImport> | null = null
    const Host = defineComponent({
      setup() {
        exposed = useRdmImport(() => 'ta-1')
        return () => h('div')
      },
    })
    mount(Host, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })

    const file = new File(['xlsx'], 'summative.xlsx')
    await exposed!.setFile(file)
    await flushPromises()
    await exposed!.confirm()
    await flushPromises()

    expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: rdmKeys.all })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: assessmentItemQueryKeys.all,
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: studentScoreQueryKeys.all,
    })
    expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: finalScoreKeys.all })
  })
})
