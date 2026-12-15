import { describe, expect, it, vi } from 'vitest'
import { fetchItemsForAssignments } from './assessmentItemApi'

const getMock = vi.fn()

vi.mock('@/shared/api/clients', () => ({
  assessmentClient: {
    GET: (...args: unknown[]) => getMock(...args),
  },
  unwrapPage: <T>(
    p: Promise<{
      data?: { data: T[]; meta: { total: number; page: number; limit: number } }
    }>,
  ) => p.then((r) => r.data!),
}))

describe('fetchItemsForAssignments', () => {
  it('chunks teachingAssignmentIds into batches of 40', async () => {
    getMock.mockReset()
    getMock.mockResolvedValue({
      data: {
        data: [{ id: 'item-1' }],
        meta: { total: 1, page: 1, limit: 1000 },
      },
    })

    const ids = Array.from({ length: 85 }, (_, i) => `ta-${i + 1}`)
    const rows = await fetchItemsForAssignments(ids)

    expect(getMock).toHaveBeenCalledTimes(3)
    expect(rows).toHaveLength(3)
  })
})
