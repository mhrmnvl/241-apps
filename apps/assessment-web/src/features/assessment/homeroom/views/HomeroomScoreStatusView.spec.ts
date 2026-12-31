// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { semesterApi } from '@/features/lookup/semester'
import { finalScoreApi } from '../../final-score/api/finalScoreApi'
import { homeroomApi } from '../api/homeroomApi'
import HomeroomScoreStatusView from './HomeroomScoreStatusView.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({}),
  useRoleGuard: () => ({ can: () => true }),
}))

type ClassScores = Awaited<ReturnType<typeof finalScoreApi.getClassroom>>

function classScores(
  placements: ClassScores['subjectPlacements'],
): ClassScores {
  const subject = (subjectId: string, name: string) => ({
    subjectId,
    name,
    passingScore: 75,
    canEditManual: false,
    submissionStatus: 'SUBMITTED' as const,
    students: [],
  })
  return {
    classroomId: 'cls-1',
    semesterId: 'sem-1',
    className: '7A',
    academicYearName: '2026/2027',
    semesterName: 'Ganjil',
    isLocked: false,
    school: { name: 'MTs Persis 241', addressLines: ['Garut'] },
    subjects: [
      subject('nahwu', 'Nahwu'),
      subject('math', 'Matematika'),
      subject('fikih', 'Fikih'),
    ],
    subjectPlacements: placements,
  }
}

async function openPage(scores: ClassScores) {
  vi.spyOn(finalScoreApi, 'getClassroom').mockResolvedValue(scores)
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: HomeroomScoreStatusView }],
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(HomeroomScoreStatusView, {
    global: { plugins: [router, [VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return wrapper
}

describe('HomeroomScoreStatusView', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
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
  })

  it('lists the subjects in the groups and the order of the service', async () => {
    const wrapper = await openPage(
      classScores([
        { subjectId: 'fikih', parentLabel: 'Agama', sortOrder: 1 },
        { subjectId: 'math', parentLabel: null, sortOrder: 2 },
        { subjectId: 'nahwu', parentLabel: 'Pesantren', sortOrder: 3 },
      ]),
    )
    const names = wrapper
      .findAll('tbody tr')
      .map((row) => row.findAll('td')[2]?.text())
    expect(names).toEqual([
      'Agama',
      'a.Fikih',
      'Matematika',
      'Pesantren',
      'a.Nahwu',
    ])
  })

  it('says that the list failed when a subject has no place', async () => {
    const wrapper = await openPage(classScores([]))
    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.text()).not.toContain('Belum ada mata pelajaran')
  })
})
