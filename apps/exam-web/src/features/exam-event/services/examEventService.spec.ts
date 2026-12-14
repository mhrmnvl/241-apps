import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

const { generateSeats, generateSupervisorSlots, getUsers, notifyError } =
  vi.hoisted(() => ({
    generateSeats: vi.fn(),
    generateSupervisorSlots: vi.fn(),
    getUsers: vi.fn(),
    notifyError: vi.fn(),
  }))
vi.mock('../api/examEventApi', () => ({
  examEventApi: { generateSeats, generateSupervisorSlots },
}))
vi.mock('./staffApi', () => ({
  staffApi: { getUsers },
}))
vi.mock('@mts241alikhlash/web-shared/utils/notify-error', () => ({
  notifyError,
}))

import { examEventService } from './examEventService'

const body = {
  mode: 'preview' as const,
  students: [{ studentId: 's1', classroomId: 'c1' }],
}

beforeEach(() => {
  vi.clearAllMocks()
})

describe('examEventService.generateSeats', () => {
  it('returns the planned seats', async () => {
    const data = { applied: false, rooms: [], seats: [] }
    generateSeats.mockResolvedValue(data)

    const result = await examEventService.generateSeats('e1', body)

    expect(generateSeats).toHaveBeenCalledWith('e1', body)
    expect(result).toEqual({ success: true, data })
  })

  it('maps a failure to an error outcome', async () => {
    generateSeats.mockRejectedValue(new Error('Kursi gagal dibuat.'))

    const result = await examEventService.generateSeats('e1', body)

    expect(result).toEqual({ success: false, error: expect.any(String) })
  })

  it('keeps the SEATS_EXIST code from the error body', async () => {
    generateSeats.mockRejectedValue(
      new ServiceRequestError(409, {
        code: 'SEATS_EXIST',
        message: 'Kursi periode ini sudah ada. Konfirmasi untuk menimpa.',
      }),
    )

    const result = await examEventService.generateSeats('e1', body)

    expect(result).toEqual({
      success: false,
      error: 'Kursi periode ini sudah ada. Konfirmasi untuk menimpa.',
      code: 'SEATS_EXIST',
    })
  })
})

describe('examEventService.generateSupervisorSlots', () => {
  it('returns the created and skipped counts', async () => {
    generateSupervisorSlots.mockResolvedValue({ created: 3, skipped: 0 })

    const result = await examEventService.generateSupervisorSlots('e1')

    expect(generateSupervisorSlots).toHaveBeenCalledWith('e1')
    expect(result).toEqual({
      success: true,
      data: { created: 3, skipped: 0 },
    })
  })

  it('maps a failure to an error outcome', async () => {
    generateSupervisorSlots.mockRejectedValue(new Error('x'))

    const result = await examEventService.generateSupervisorSlots('e1')

    expect(result).toEqual({ success: false, error: expect.any(String) })
  })
})

describe('examEventService.loadStaff', () => {
  it('fetches across multiple pages using limit 100 and sorts by identifier', async () => {
    getUsers.mockImplementation(
      ({ page }: { roleCode: string; page: number; limit: number }) =>
        Promise.resolve({
          data:
            page === 1
              ? [{ id: 'u2', identifier: 'guru.b' }]
              : [{ id: 'u1', identifier: 'guru.a' }],
          meta: { total: 101, page, limit: 100 },
        }),
    )

    const staff = await examEventService.loadStaff('EXAM_SUPERVISOR')

    expect(getUsers).toHaveBeenCalledWith({
      roleCode: 'EXAM_SUPERVISOR',
      page: 1,
      limit: 100,
    })
    expect(getUsers).toHaveBeenCalledWith({
      roleCode: 'EXAM_SUPERVISOR',
      page: 2,
      limit: 100,
    })
    expect(staff).toEqual([
      { id: 'u1', identifier: 'guru.a' },
      { id: 'u2', identifier: 'guru.b' },
    ])
  })

  it('returns empty list without error toast when caller lacks users.read (403)', async () => {
    getUsers.mockRejectedValue(
      new ServiceRequestError(403, { message: 'Forbidden resource' }),
    )

    const staff = await examEventService.loadStaff('EXAM_SUPERVISOR')

    expect(staff).toEqual([])
    expect(notifyError).not.toHaveBeenCalled()
  })
})
