// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import HomeroomDataView from './HomeroomDataView.vue'
import { homeroomApi } from '../api/homeroomApi'
import { finalScoreApi } from '../../final-score/api/finalScoreApi'
import { semesterApi } from '@/features/lookup/semester'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
  useAuthSession: () => ({ hasPermission: () => true }),
}))

vi.mock('@mts241alikhlash/web-shared/composables/useBreadcrumbs', () => ({
  useBreadcrumbs: vi.fn(),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

describe('HomeroomDataView', () => {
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
        type: { id: 'st-1', name: 'Ganjil', sequence: 1 },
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
    vi.spyOn(homeroomApi, 'getData').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      isEvenSemester: false,
      cocurricularActivityCount: 1,
      students: [
        {
          enrollmentId: 'enr-1',
          studentName: 'Siti Aminah',
          studentNis: '241002',
          studentNisn: '0023456789',
          gender: 'FEMALE',
          extracurriculars: [],
          cocurriculars: [
            {
              dimension: 'Keimanan',
              level: 'B',
              predicate: 'baik',
              description: 'Baik',
            },
          ],
          achievements: [],
          worshipConduct: 'A',
          moralConduct: 'A',
          diligence: 'A',
          sickDays: 0,
          excusedDays: 0,
          absentDays: 0,
          homeroomNote: 'Sangat baik.',
        },
      ],
    })
    vi.spyOn(homeroomApi, 'getLegger').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      className: '7A',
      academicYearName: '2026/2027',
      semesterName: 'Ganjil',
      school: {
        name: 'MTs Persis 241',
        addressLines: ['Garut'],
      },
      subjects: [],
      students: [],
    })
    vi.spyOn(homeroomApi, 'getIdentity').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      isEvenSemester: false,
      school: {
        name: 'MTs Persis 241',
        addressLines: ['Garut'],
      },
      settings: { conductScale: [] },
      signers: {
        homeroom: { numberLabel: 'NUPTK', name: 'Wali Kelas' },
        principal: { numberLabel: 'NUPTK', name: 'Kepala Madrasah' },
      },
      students: [],
    })
    vi.spyOn(finalScoreApi, 'getClassroom').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      className: '7A',
      academicYearName: '2026/2027',
      semesterName: 'Ganjil',
      school: {
        name: 'MTs Persis 241',
        addressLines: ['Garut'],
      },
      subjects: [],
    })
  })

  it('auto-selects single classroom, shows student completeness, and saves detail changes', async () => {
    const saveSpy = vi
      .spyOn(homeroomApi, 'saveData')
      .mockResolvedValue({ saved: 1 })
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        {
          path: '/class-teacher/report-data',
          component: HomeroomDataView,
        },
      ],
    })
    await router.push('/class-teacher/report-data')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      setup: () => () => h(TooltipProvider, null, () => h(HomeroomDataView)),
    })
    const wrapper = mount(Host, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient }]],
      },
    })

    await flushPromises()
    expect(wrapper.text()).toContain('Siti Aminah')
    expect(wrapper.text()).toContain('Lengkap')

    await router.push({
      path: '/class-teacher/report-data',
      query: { student: 'enr-1' },
    })
    await flushPromises()

    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Simpan'))
    expect(saveBtn).toBeDefined()
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledWith(
      'cls-1',
      [expect.objectContaining({ enrollmentId: 'enr-1' })],
      'sem-1',
    )
  })
})
