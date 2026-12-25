import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { usePackageBulkEdit } from './usePackageBulkEdit'

const { loadQuestions, updateQuestion, push } = vi.hoisted(() => ({
  loadQuestions: vi.fn(),
  updateQuestion: vi.fn(),
  push: vi.fn(),
}))
vi.mock('vue-router', () => ({ useRouter: () => ({ push }) }))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { loadQuestions, updateQuestion },
}))

const question = (number: number) => ({
  questionId: `q${number}`,
  questionVersion: 1,
  position: number,
  type: 'TRUE_FALSE' as const,
  bodyHtml: `<p>Soal ${number}</p>`,
  content: { answer: { value: true } },
  points: 2,
  resolution: 'NORMAL' as const,
})

const edit = () => usePackageBulkEdit(ref('p1'))

describe('usePackageBulkEdit', () => {
  beforeEach(() => vi.clearAllMocks())

  it('opens fifty questions with one request', async () => {
    loadQuestions.mockResolvedValue(
      Array.from({ length: 50 }, (_, index) => question(index + 1)),
    )
    const bulk = edit()

    await bulk.loadCards()

    expect(loadQuestions).toHaveBeenCalledExactlyOnceWith('p1')
    expect(bulk.cards.value.map((card) => card.questionId)).toEqual(
      Array.from({ length: 50 }, (_, index) => `q${index + 1}`),
    )
    expect(bulk.dirtyCount.value).toBe(0)
  })

  it('says so when the questions cannot be loaded', async () => {
    loadQuestions.mockRejectedValue(new Error('down'))
    const bulk = edit()

    await bulk.loadCards()

    expect(bulk.cards.value).toEqual([])
    expect(bulk.formError.value).toBe(
      'Soal tidak dapat dimuat. Muat ulang halaman.',
    )
  })

  it('saves only the question that was changed', async () => {
    loadQuestions.mockResolvedValue([question(1), question(2)])
    updateQuestion.mockResolvedValue({ success: true, data: {} })
    const bulk = edit()
    await bulk.loadCards()

    bulk.selectCard(1)
    bulk.addPoints('3')
    await bulk.save()

    expect(updateQuestion).toHaveBeenCalledExactlyOnceWith('p1', 'q2', {
      points: 3,
    })
    expect(push).toHaveBeenCalledWith('/exam/packages/p1')
  })
})
