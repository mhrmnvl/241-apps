// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import MyRaporView from './MyRaporView.vue'
import { raporApi } from '../api/raporApi'
import { studentScoreApi } from '@/features/assessment/student-score'
import type { ReportCardDetailDto, ReportCardDto } from '../types'

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const sampleMine: ReportCardDto = {
  id: 'rc-1',
  enrollmentId: 'enr-1',
  totalAverage: 89.25,
  rank: 2,
  isPublished: true,
  employeeNote: null,
  subjects: [],
  createdAt: '2026-12-01T00:00:00Z',
  updatedAt: '2026-12-01T00:00:00Z',
  enrollment: {
    id: 'enr-1',
    classroomId: 'cls-1',
    semesterId: 'sem-1',
    classroom: { code: '7A', name: 'Kelas 7A', gradeName: 'VII' },
    semester: {
      academicYear: { name: '2026/2027' },
      type: { name: 'ODD' },
    },
    student: {
      nis: '241001',
      nisn: '0012345678',
      user: { profile: { name: 'Ahmad Fauzi', gender: 'MALE' } },
    },
  },
}

const sampleDetail: ReportCardDetailDto = {
  ...sampleMine,
  attendance: { ABSENT: 0, SICK: 1, EXCUSED: 2 },
  subjects: [
    {
      id: 'rcs-1',
      reportCardId: 'rc-1',
      subjectId: 'sub-1',
      subjectName: 'Matematika',
      subjectCode: 'MTK',
      passingScore: 75,
      score: 90,
      predicate: 'A',
      description: 'Sangat Baik',
      isComplete: true,
    },
  ],
}

describe('MyRaporView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('displays published summary and opens detail dialog with own scores', async () => {
    vi.spyOn(raporApi, 'getMine').mockResolvedValue({
      data: [sampleMine],
      meta: {
        total: 1,
        page: 1,
        limit: 100,
        summary: { averageScore: 89.25, published: 1, draft: 0 },
      },
    })
    const detailSpy = vi
      .spyOn(raporApi, 'getMyRaporDetail')
      .mockResolvedValue(sampleDetail)
    const scoresSpy = vi
      .spyOn(studentScoreApi, 'listMyScores')
      .mockResolvedValue([])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      setup: () => () => h(TooltipProvider, null, () => h(MyRaporView)),
    })
    const wrapper = mount(Host, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: { DialogPortal: { template: '<div><slot /></div>' } },
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('89.25')
    expect(wrapper.text()).toContain('Rapor Terbit')
    expect(wrapper.text()).toContain('Ganjil – 2026/2027')

    const row = wrapper.find('tbody tr')
    await row.trigger('click')
    await flushPromises()

    expect(detailSpy).toHaveBeenCalledWith('rc-1')
    expect(scoresSpy).toHaveBeenCalledWith({ enrollmentId: 'enr-1' })
    expect(wrapper.text()).toContain('Matematika')
  })
})
