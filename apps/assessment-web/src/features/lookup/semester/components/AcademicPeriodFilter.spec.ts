// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import AcademicPeriodFilter from './AcademicPeriodFilter.vue'

const hasPermissionMock = vi.fn<(perm: string) => boolean>()
const listAllMock = vi.fn()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({ hasPermission: hasPermissionMock }),
}))

vi.mock('../api/semesterApi', () => ({
  semesterApi: {
    listAll: (...args: unknown[]) => listAllMock(...args),
  },
}))

function mountFilter(props: Record<string, unknown> = {}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(AcademicPeriodFilter, {
    props,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })
}

describe('AcademicPeriodFilter', () => {
  beforeEach(() => {
    hasPermissionMock.mockReset()
    listAllMock.mockReset()
  })

  it('does not call GET /semesters when semesters.read is missing', async () => {
    hasPermissionMock.mockReturnValue(false)
    mountFilter()
    await flushPromises()
    expect(listAllMock).not.toHaveBeenCalled()
  })

  it('loads semesters and auto-selects the active semester when semesters.read is granted', async () => {
    hasPermissionMock.mockImplementation((perm) => perm === 'semesters.read')
    listAllMock.mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 't-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: false,
        academicYear: { id: 'ay-1', name: '2026/2027', startYear: 2026 },
        type: { id: 't-1', code: 'ODD', name: 'Ganjil' },
      },
      {
        id: 'sem-2',
        academicYearId: 'ay-1',
        typeId: 't-2',
        startDate: '2027-01-01',
        endDate: '2027-06-30',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027', startYear: 2026 },
        type: { id: 't-2', code: 'EVEN', name: 'Genap' },
      },
    ])

    const wrapper = mountFilter()
    await flushPromises()
    expect(listAllMock).toHaveBeenCalledTimes(1)
    expect(wrapper.emitted('update:semesterId')?.at(-1)).toEqual(['sem-2'])
  })
})
