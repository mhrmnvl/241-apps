// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import MyReportCardView from './MyReportCardView.vue'
import { reportCardApi } from '../api/reportCardApi'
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
      type: { name: 'Ganjil' },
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
  employeeNote: 'Pertahankan semangat belajar',
  classSize: 28,
  personality: [{ aspect: 'Ibadah', letter: 'A', description: 'Sangat Baik' }],
  extracurriculars: [
    { name: 'Pramuka', predicate: 'A', description: 'Aktif dalam kegiatan' },
  ],
  cocurriculars: [
    {
      dimension: 'Kemandirian',
      level: 'SB',
      predicate: 'Sangat Baik',
      description: 'Mandiri dalam tugas',
    },
  ],
  achievements: [
    {
      name: 'Juara 1 MTQ',
      field: 'Keagamaan',
      level: 'Kabupaten',
      rank: 'Juara 1',
    },
  ],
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

describe('MyReportCardView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('lists published report cards and drills down into subjects, conduct, and activities tabs', async () => {
    vi.spyOn(reportCardApi, 'getMine').mockResolvedValue({
      data: [sampleMine],
      meta: {
        total: 1,
        page: 1,
        limit: 100,
        summary: { averageScore: 89.25, published: 1, draft: 0 },
      },
    })
    const detailSpy = vi
      .spyOn(reportCardApi, 'getMyReportCardDetail')
      .mockResolvedValue(sampleDetail)
    const scoresSpy = vi
      .spyOn(studentScoreApi, 'listMyScores')
      .mockResolvedValue([])

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      setup: () => () => h(TooltipProvider, null, () => h(MyReportCardView)),
    })
    const wrapper = mount(Host, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('2026/2027')
    expect(wrapper.text()).toContain('Ganjil')
    expect(wrapper.text()).toContain('89.25')

    const row = wrapper.find('tbody tr')
    await row.trigger('click')
    await flushPromises()

    expect(detailSpy).toHaveBeenCalledWith('rc-1')
    expect(scoresSpy).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Detail Rapor')
    expect(wrapper.text()).toContain('2 dari 28')
    expect(wrapper.text()).toContain('Pertahankan semangat belajar')
    expect(wrapper.text()).toContain('Matematika')

    const personalityTab = wrapper
      .findAll('button[role="tab"]')
      .find((b) => b.text().includes('Sikap'))
    await personalityTab?.trigger('mousedown', { button: 0 })
    await personalityTab?.trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Ibadah')

    const activitiesTab = wrapper
      .findAll('button[role="tab"]')
      .find((b) => b.text().includes('Kegiatan & Prestasi'))
    await activitiesTab?.trigger('mousedown', { button: 0 })
    await activitiesTab?.trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Pramuka')
    expect(wrapper.text()).toContain('Kemandirian')
    expect(wrapper.text()).toContain('Juara 1 MTQ')
  })
})
