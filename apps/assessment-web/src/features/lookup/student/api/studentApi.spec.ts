import { expect, it, vi } from 'vitest'
import { studentApi } from './studentApi'

const { GET } = vi.hoisted(() => ({ GET: vi.fn() }))
vi.mock('@/shared/api/clients', async (original) => ({
  ...(await original<typeof import('@/shared/api/clients')>()),
  studentClient: { GET },
}))

it('counts students without downloading them', async () => {
  GET.mockResolvedValue({
    data: { data: [{ id: 's1' }], meta: { total: 32, page: 1, limit: 1 } },
    response: new Response(null, { status: 200 }),
  })

  await expect(
    studentApi.count({ classroomId: 'c1', semesterId: 'sem-1' }),
  ).resolves.toBe(32)

  expect(GET).toHaveBeenCalledExactlyOnceWith('/students', {
    params: {
      query: { classroomId: 'c1', semesterId: 'sem-1', page: 1, limit: 1 },
    },
  })
})
