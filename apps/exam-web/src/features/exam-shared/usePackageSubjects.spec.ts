// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'

const { GET, getSubjects } = vi.hoisted(() => ({
  GET: vi.fn(),
  getSubjects: vi.fn(),
}))

vi.mock('@/shared/api/clients', () => ({
  examClient: { GET },
}))
vi.mock('@/features/lookup/subject', () => ({
  subjectApi: { getSubjects },
}))

import { usePackageSubjects } from './usePackageSubjects'

describe('usePackageSubjects', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('loads approved and locked packages plus subjects via paged fetches', async () => {
    GET.mockImplementation(
      (_path: string, opts: { params: { query: { status?: string } } }) => {
        const rows =
          opts.params.query.status === 'APPROVED'
            ? [{ id: 'p1', subjectId: 's-math' }]
            : [{ id: 'p2', subjectId: 's-tafsir' }]
        return Promise.resolve({
          data: { data: rows, meta: { total: 1, page: 1, limit: 100 } },
          response: new Response(null, { status: 200 }),
        })
      },
    )
    getSubjects.mockResolvedValue({
      data: [
        { id: 's-math', name: 'Matematika' },
        { id: 's-tafsir', name: "Tafsir Al-Qur'an" },
      ],
      meta: { total: 2, page: 1, limit: 100 },
    })

    let subjectOf!: ReturnType<typeof usePackageSubjects>['subjectOf']
    const wrapper = mount(
      defineComponent({
        setup() {
          subjectOf = usePackageSubjects().subjectOf
          return () => null
        },
      }),
    )
    await flushPromises()

    expect(GET).toHaveBeenCalledWith('/exam-packages', {
      params: { query: { status: 'APPROVED', page: 1, limit: 100 } },
    })
    expect(GET).toHaveBeenCalledWith('/exam-packages', {
      params: { query: { status: 'LOCKED', page: 1, limit: 100 } },
    })
    expect(getSubjects).toHaveBeenCalledWith({ page: 1, limit: 100 })
    expect(subjectOf('p1', 'UAS Matematika Kelas 7')).toBe('Matematika')
    expect(subjectOf('p2', 'Fallback')).toBe("Tafsir Al-Qur'an")
    expect(subjectOf(null, null, 's-tafsir')).toBe("Tafsir Al-Qur'an")
    expect(subjectOf(null, null)).toBe('-')
    wrapper.unmount()
  })
})
