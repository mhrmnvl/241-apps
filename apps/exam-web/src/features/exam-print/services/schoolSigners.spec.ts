import { beforeEach, describe, expect, it, vi } from 'vitest'
import { loadSchoolSigners } from './schoolSigners'

const { get } = vi.hoisted(() => ({ get: vi.fn() }))

vi.mock('@/shared/api/clients', () => ({
  employeeClient: { GET: get },
  unwrap: async (request: Promise<unknown>) => request,
}))

const official = (code: string, name: string) => ({
  code,
  name,
  employeeId: name,
  title: code,
  nip: null,
})

describe('loadSchoolSigners', () => {
  beforeEach(() => get.mockReset())

  it('takes the first holder of each position', async () => {
    get.mockResolvedValue([
      official('PRINCIPAL', 'Kepala Satu'),
      official('PRINCIPAL', 'Kepala Dua'),
      official('VICE_PRINCIPAL_CURRICULUM', 'Wakamad'),
    ])
    expect(await loadSchoolSigners()).toEqual({
      principal: 'Kepala Satu',
      curriculum: 'Wakamad',
    })
  })

  it('leaves a vacant position empty', async () => {
    get.mockResolvedValue([])
    expect(await loadSchoolSigners()).toEqual({
      principal: null,
      curriculum: null,
    })
  })
})
