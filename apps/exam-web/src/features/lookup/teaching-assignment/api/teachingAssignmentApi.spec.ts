import { beforeEach, describe, expect, it, vi } from 'vitest'

const { GET, can } = vi.hoisted(() => ({
  GET: vi.fn(),
  can: vi.fn(),
}))

vi.mock('@/shared/api/clients', () => ({ academicClient: { GET } }))
vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can }),
}))

import { teachingAssignmentApi } from './teachingAssignmentApi'
import { loadAssignments } from '../loadAssignments'

const page = {
  data: { data: [{ id: 't' }], meta: { total: 1, page: 1, limit: 2 } },
  response: new Response(null, { status: 200 }),
}

beforeEach(() => {
  vi.clearAllMocks()
  GET.mockResolvedValue(page)
})

describe('teachingAssignmentApi', () => {
  it('lists all assignments', async () => {
    const result = await teachingAssignmentApi.getTeachingAssignments({
      subjectId: 's',
    })
    expect(result.data).toEqual([{ id: 't' }])
    expect(GET).toHaveBeenCalledWith('/teaching-assignments', {
      params: { query: { subjectId: 's' } },
    })
  })

  it('lists own assignments', async () => {
    const result = await teachingAssignmentApi.getMyTeachingAssignments({
      limit: 2,
    })
    expect(result.meta.total).toBe(1)
    expect(GET).toHaveBeenCalledWith('/teaching-assignments/me', {
      params: { query: { limit: 2 } },
    })
  })
})

describe('loadAssignments', () => {
  it('loads all pages across /teaching-assignments when caller has teaching-assignments.read', async () => {
    can.mockImplementation(
      (perm: string) => perm === 'teaching-assignments.read',
    )
    GET.mockImplementation(
      (
        _path: string,
        opts: { params: { query: { page?: number; limit?: number } } },
      ) => {
        const p = opts.params.query.page ?? 1
        return Promise.resolve({
          data: {
            data: [{ id: `t-${p}` }],
            meta: { total: 120, page: p, limit: 100 },
          },
          response: new Response(null, { status: 200 }),
        })
      },
    )

    const result = await loadAssignments({ subjectId: 's' })

    expect(GET).toHaveBeenCalledWith('/teaching-assignments', {
      params: { query: { subjectId: 's', page: 1, limit: 100 } },
    })
    expect(GET).toHaveBeenCalledWith('/teaching-assignments', {
      params: { query: { subjectId: 's', page: 2, limit: 100 } },
    })
    expect(result).toEqual({
      rows: [{ id: 't-1' }, { id: 't-2' }],
      total: 2,
    })
  })
})
