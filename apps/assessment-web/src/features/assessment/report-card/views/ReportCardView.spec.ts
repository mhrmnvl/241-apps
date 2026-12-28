// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h, type VNode } from 'vue'
import type { ActionQuestion } from '@mts241alikhlash/ui'
import ReportCardView from './ReportCardView.vue'
import { buildReportCardColumns } from '../components/reportCardColumns'
import { reportCardApi } from '../api/reportCardApi'
import { homeroomApi } from '../../homeroom/api/homeroomApi'
import { classroomApi } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import type { ReportCardDto } from '../types'

const permissionsState = vi.hoisted(() => ({
  granted: new Set<string>(),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => permissionsState.granted.has(perm),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), promise: vi.fn() },
}))

const sampleReportCard: ReportCardDto = {
  id: 'rc-1',
  enrollmentId: 'enr-1',
  totalAverage: 88.5,
  rank: 1,
  isPublished: false,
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

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const Host = defineComponent({
    setup: () => () => h(TooltipProvider, null, () => h(ReportCardView)),
  })
  return mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        AlertDialogPortal: { template: '<div><slot /></div>' },
        DropdownMenuPortal: { template: '<div><slot /></div>' },
      },
    },
  })
}

describe('ReportCardView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    permissionsState.granted = new Set()
    vi.spyOn(semesterApi, 'listAll').mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
    vi.spyOn(reportCardApi, 'getReportCards').mockResolvedValue({
      data: [sampleReportCard],
      meta: {
        total: 1,
        page: 1,
        limit: 100,
        summary: { averageScore: 88.5, published: 0, draft: 1 },
      },
    })
  })

  it('falls back to GET /classrooms when homeroom-records.read is missing and classrooms.read is granted', async () => {
    permissionsState.granted = new Set([
      'report-cards.read',
      'semesters.read',
      'classrooms.read',
      'report-cards.publish',
    ])
    const homeroomSpy = vi.spyOn(homeroomApi, 'getClassrooms')
    const classroomSpy = vi.spyOn(classroomApi, 'listAll').mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        name: 'Kelas 7A',
        displayName: '7A',
        academicYearId: 'ay-1',
        capacity: 30,
        gradeId: 'grd-1',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
        grade: { id: 'grd-1', name: 'VII', level: 7, isActive: true },
        classroomSupervisors: [],
      },
    ])
    const bulkGenSpy = vi.spyOn(reportCardApi, 'bulkGenerateReportCard')

    const wrapper = mountView()
    await flushPromises()

    expect(homeroomSpy).not.toHaveBeenCalled()
    expect(classroomSpy).toHaveBeenCalledWith({ academicYearId: 'ay-1' })
    expect(bulkGenSpy).not.toHaveBeenCalled()
    expect(wrapper.text()).toContain('Ahmad Fauzi')
    expect(
      wrapper.findAll('button').some((b) => b.text().includes('Terbitkan')),
    ).toBe(true)
  })

  it('gates row publish action on report-cards.publish rather than report-cards.update', async () => {
    permissionsState.granted = new Set([
      'report-cards.read',
      'report-cards.update',
      'report-cards.create',
      'homeroom-records.read',
      'semesters.read',
    ])
    vi.spyOn(homeroomApi, 'getClassrooms').mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        name: 'Kelas 7A',
        gradeId: 'grd-1',
        gradeName: 'VII',
        gradeLevel: 7,
      },
    ])
    const bulkGenSpy = vi
      .spyOn(reportCardApi, 'bulkGenerateReportCard')
      .mockResolvedValue({
        generated: 1,
        skipped: 0,
        skippedEnrollmentIds: [],
        total: 1,
      })

    const wrapper = mountView()
    await flushPromises()

    expect(bulkGenSpy).toHaveBeenCalledWith({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
    })
    expect(
      wrapper.findAll('button').some((b) => b.text().includes('Terbitkan')),
    ).toBe(false)
    expect(wrapper.html()).not.toContain('Batalkan Terbit')
  })
})

describe('the question before one report card is published', () => {
  const question = (reportCard: ReportCardDto) => {
    const cell = buildReportCardColumns({
      canPublish: true,
      onTogglePublish: vi.fn(),
    }).find((column) => column.id === 'actions')!.cell as unknown as (ctx: {
      row: { original: ReportCardDto }
    }) => VNode
    const { items } = cell({ row: { original: reportCard } }).props as {
      items: { question?: ActionQuestion }[]
    }
    return items[0].question
  }

  it('names the student, and what publishing and taking back do', () => {
    expect(question(sampleReportCard)).toEqual({
      title: 'Terbitkan Rapor?',
      description:
        'Rapor Ahmad Fauzi langsung terlihat oleh siswa dan orang tua.',
    })
    expect(
      question({ ...sampleReportCard, isPublished: true })?.description,
    ).toContain('Ahmad Fauzi dikembalikan ke draf')
  })

  it('asks nothing about a card without scores, which is refused at once', () => {
    expect(question({ ...sampleReportCard, totalAverage: null })).toBe(
      undefined,
    )
    expect(question({ ...sampleReportCard, totalAverage: 0 })).toBeDefined()
  })
})
