import { beforeEach, describe, expect, it, vi } from 'vitest'

const { GET } = vi.hoisted(() => ({ GET: vi.fn() }))

vi.mock('@/shared/api/clients', () => ({ examClient: { GET } }))

import { examPrintApi } from './examPrintApi'

const ok = (data: unknown, meta?: unknown) => ({
  data: { data, meta },
  response: new Response(null, { status: 200 }),
})

beforeEach(() => {
  vi.clearAllMocks()
})

describe('examPrintApi', () => {
  it('fetches the print pack of an event', async () => {
    GET.mockResolvedValue(ok({ event: { id: 'e1' }, rooms: [], warnings: [] }))
    await expect(examPrintApi.getPrintPack('e1')).resolves.toEqual({
      event: { id: 'e1' },
      rooms: [],
      warnings: [],
    })
    expect(GET).toHaveBeenCalledWith('/exam-events/{id}/print-pack', {
      params: { path: { id: 'e1' }, query: { roomId: undefined } },
    })
  })

  it('lists the schedules of an event window', async () => {
    GET.mockResolvedValue(ok([{ id: 's' }], { total: 1, page: 1, limit: 100 }))
    await examPrintApi.getSchedules(
      {
        id: 'e1',
        name: 'ASAS',
        startsAt: '2026-11-09T00:00:00.000Z',
        endsAt: '2026-11-14T00:00:00.000Z',
      },
      1,
      100,
    )
    expect(GET).toHaveBeenCalledWith('/exam-schedules', {
      params: {
        query: {
          page: 1,
          limit: 100,
          status: 'SCHEDULED',
          dateFrom: '2026-11-09T00:00:00.000Z',
          dateTo: '2026-11-14T00:00:00.000Z',
        },
      },
    })
  })
})
