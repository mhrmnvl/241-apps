// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import LeggerView from './LeggerView.vue'
import { homeroomApi } from '../api/homeroomApi'
import { semesterApi } from '@/features/lookup/semester'
import * as printModule from '@/shared/print'
import type { LeggerDto } from '../types'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
  useAuthSession: () => ({ hasPermission: () => true }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const sampleLegger: LeggerDto = {
  classroomId: 'cls-1',
  semesterId: 'sem-1',
  className: '7A',
  academicYearName: '2026/2027',
  semesterName: 'Ganjil',
  school: {
    name: 'MTs Persis 241',
    addressLines: ['Garut'],
  },
  subjects: [
    { subjectId: 'sub-1', name: 'Matematika', code: 'MTK', group: null },
  ],
  students: [
    {
      enrollmentId: 'enr-1',
      studentName: 'Ahmad Fauzi',
      studentNis: '241001',
      scores: { 'sub-1': 88 },
      total: 88,
      average: 88,
      rank: 1,
      absence: { sickDays: 1, excusedDays: 0, absentDays: 0 },
    },
  ],
}

describe('LeggerView', () => {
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
    vi.spyOn(homeroomApi, 'getLegger').mockResolvedValue(sampleLegger)
  })

  it('opens print tab and writes rendered legger HTML on Cetak click', async () => {
    const fakeTab: printModule.PrintWindowLike = {
      closed: false,
      document: {
        open: vi.fn(),
        write: vi.fn(),
        close: vi.fn(),
        querySelectorAll: () => document.querySelectorAll('nonexistent'),
      },
      focus: vi.fn(),
      print: vi.fn(),
      close: vi.fn(),
    }
    const openSpy = vi
      .spyOn(printModule, 'openPrintTab')
      .mockReturnValue(fakeTab)
    const buildSpy = vi.spyOn(printModule, 'buildLeggerHtml')
    const writeSpy = vi
      .spyOn(printModule, 'writeAndPrintHtml')
      .mockResolvedValue(undefined)

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const wrapper = mount(LeggerView, {
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Ahmad Fauzi')
    expect(wrapper.text()).toContain('Matematika')

    const printBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Cetak'))
    expect(printBtn).toBeDefined()
    await printBtn?.trigger('click')
    await flushPromises()

    expect(openSpy).toHaveBeenCalledTimes(1)
    expect(buildSpy).toHaveBeenCalledWith(sampleLegger)
    expect(writeSpy).toHaveBeenCalledWith(
      fakeTab,
      expect.stringContaining('Ahmad Fauzi'),
    )
  })
})
