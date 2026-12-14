// @vitest-environment happy-dom
import { defineComponent, ref } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { examScoreApi } from '../api/examScoreApi'
import { useScoreList } from './useScoreList'

vi.mock('../api/examScoreApi', () => ({
  examScoreApi: {
    listAllScores: vi.fn(),
  },
}))

const mockedListAll = vi.mocked(examScoreApi.listAllScores)

describe('useScoreList', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('loads scores for selected semester via listAllScores', async () => {
    mockedListAll.mockResolvedValue([
      {
        id: 'es-1',
        examSessionId: 'sess-1',
        enrollmentId: 'enr-1',
        studentId: 'stu-1',
        studentName: 'Ahmad',
        studentNis: '241001',
        studentGender: 'MALE',
        subjectId: 'sub-1',
        gradeId: 'grd-1',
        classroomId: 'cls-1',
        classroomName: '7A',
        semesterId: 'sem-1',
        examTitle: 'ASAS',
        eventId: 'ev-1',
        eventName: 'ASAS Ganjil',
        examType: 'FINAL',
        rawScore: 80,
        maxScore: 100,
        score: 80,
        gradedAt: '2026-01-01T00:00:00Z',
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
    expect(mockedListAll).toHaveBeenCalledWith({ semesterId: 'sem-1' })
    expect(result?.scores.value).toHaveLength(1)
    expect(result?.listError.value).toBeNull()
  })
})
