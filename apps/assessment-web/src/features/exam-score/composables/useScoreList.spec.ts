// @vitest-environment happy-dom
import { defineComponent, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { examScoreApi } from '../api/examScoreApi'
import { useScoreList } from './useScoreList'

vi.mock('../api/examScoreApi', () => ({
  examScoreApi: {
    listGroups: vi.fn(),
  },
}))

const mockedListGroups = vi.mocked(examScoreApi.listGroups)

describe('useScoreList', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('loads the exams of the selected semester', async () => {
    mockedListGroups.mockResolvedValue([
      {
        semesterId: 'sem-1',
        eventId: 'ev-1',
        eventName: 'ASAS Ganjil',
        examType: 'FINAL',
        examTitle: 'ASAS',
        gradeId: 'grd-1',
        classroomId: 'cls-1',
        classroomName: '7A',
        subjectId: 'sub-1',
      },
    ])

    const semesterId = ref('sem-1')
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    let result: ReturnType<typeof useScoreList> | undefined
    mount(
      defineComponent({
        setup() {
          result = useScoreList({ semesterId })
          return () => null
        },
      }),
      {
        global: {
          plugins: [[VueQueryPlugin, { queryClient }]],
        },
      },
    )

    await flushPromises()
    expect(mockedListGroups).toHaveBeenCalledWith('sem-1')
    expect(result?.groups.value).toHaveLength(1)
    expect(result?.listError.value).toBeNull()
  })
})
