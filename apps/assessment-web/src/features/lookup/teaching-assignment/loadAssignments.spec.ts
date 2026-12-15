import { beforeEach, describe, expect, it, vi } from 'vitest'
import { loadAssignments } from './loadAssignments'

const canMock = vi.fn<(perm: string) => boolean>()
const getMineMock = vi.fn()
const getAllMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: canMock }),
}))

vi.mock('./api/teachingAssignmentApi', () => ({
  teachingAssignmentApi: {
    listMine: (...args: unknown[]) => getMineMock(...args),
    listAll: (...args: unknown[]) => getAllMock(...args),
  },
}))

describe('loadAssignments', () => {
  beforeEach(() => {
    canMock.mockReset()
    getMineMock.mockReset()
    getAllMock.mockReset()
  })

  it('returns empty rows without calling API when user has neither permission', async () => {
    canMock.mockReturnValue(false)
    const result = await loadAssignments({ semesterId: 'sem-1' })

    expect(result).toEqual({ rows: [], total: 0 })
    expect(getMineMock).not.toHaveBeenCalled()
    expect(getAllMock).not.toHaveBeenCalled()
  })

  it('loads own assignments first when teaching-assignments.read-own is granted', async () => {
    canMock.mockImplementation(
      (perm) => perm === 'teaching-assignments.read-own',
    )
    getMineMock.mockResolvedValue([{ id: 'ta-1' }])

    const result = await loadAssignments({ semesterId: 'sem-1' })
    expect(result).toEqual({ rows: [{ id: 'ta-1' }], total: 1 })
    expect(getMineMock).toHaveBeenCalledWith({ semesterId: 'sem-1' })
    expect(getAllMock).not.toHaveBeenCalled()
  })

  it('falls back to all assignments when own is empty and teaching-assignments.read is granted', async () => {
    canMock.mockImplementation(
      (perm) =>
        perm === 'teaching-assignments.read-own' ||
        perm === 'teaching-assignments.read',
    )
    getMineMock.mockResolvedValue([])
    getAllMock.mockResolvedValue([{ id: 'ta-2' }, { id: 'ta-3' }])

    const result = await loadAssignments({ semesterId: 'sem-1' })
    expect(result).toEqual({
      rows: [{ id: 'ta-2' }, { id: 'ta-3' }],
      total: 2,
    })
    expect(getAllMock).toHaveBeenCalledWith({ semesterId: 'sem-1' })
  })
})
