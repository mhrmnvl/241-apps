import { afterEach, describe, expect, it, vi } from 'vitest'
import { agendaService } from './agendaService'

describe('agendaService', () => {
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('fetches upcoming agenda using native fetch and returns data array', async () => {
    const items = [
      {
        id: 'ag-1',
        title: 'Rapat Guru',
        startTime: '2026-12-10T08:00:00Z',
        endTime: null,
        location: 'Aula',
      },
    ]
    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(
      new Response(JSON.stringify({ statusCode: 200, data: items }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      }),
    )

    const result = await agendaService.upcoming(3)
    expect(fetchSpy).toHaveBeenCalledWith(
      '/portal/public/agenda?scope=upcoming&limit=3',
    )
    expect(result).toEqual(items)
  })

  it('returns empty array on non-2xx response or network error', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(
      new Response(null, { status: 503 }),
    )
    expect(await agendaService.upcoming(3)).toEqual([])

    vi.spyOn(globalThis, 'fetch').mockRejectedValueOnce(new Error('offline'))
    expect(await agendaService.upcoming(3)).toEqual([])
  })
})
