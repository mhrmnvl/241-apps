import { describe, expect, it, vi } from 'vitest'
import { examItemImportApi } from './examItemImportApi'

const getMock = vi.fn()
const postMock = vi.fn()

vi.mock('@/shared/api/clients', () => ({
  assessmentClient: {
    GET: (...args: unknown[]) => getMock(...args),
    POST: (...args: unknown[]) => postMock(...args),
  },
  unwrap: <T>(p: Promise<{ data?: { data: T } }>) =>
    p.then((r) => r.data!.data),
}))

describe('examItemImportApi', () => {
  it('lists exam titles for a teaching assignment', async () => {
    getMock.mockResolvedValue({
      data: { data: { titles: ['ASTS Ganjil', 'ASAS Ganjil'] } },
    })

    await expect(examItemImportApi.listTitles('ta-1')).resolves.toEqual([
      'ASTS Ganjil',
      'ASAS Ganjil',
    ])
  })

  it('previews and applies an exam import', async () => {
    postMock
      .mockResolvedValueOnce({
        data: {
          data: {
            examTitle: 'ASAS',
            itemName: 'ASAS',
            itemExists: false,
            matched: [],
            unmatched: [],
          },
        },
      })
      .mockResolvedValueOnce({
        data: {
          data: {
            assessmentItemId: 'item-1',
            examTitle: 'ASAS',
            applied: 24,
            unmatched: 0,
          },
        },
      })

    const preview = await examItemImportApi.preview('ta-1', 'ASAS')
    expect(preview.examTitle).toBe('ASAS')

    const applied = await examItemImportApi.apply('ta-1', 'ASAS')
    expect(applied.applied).toBe(24)
  })
})
