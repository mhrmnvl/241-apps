// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import PrintRaporView from './PrintRaporView.vue'
import { homeroomApi } from '../../homeroom/api/homeroomApi'
import { raporFormatApi } from '../../rapor-format/api/raporFormatApi'
import { semesterApi } from '@/features/lookup/semester'
import * as printModule from '@/shared/print'
import type { RaporPrintDataDto } from '../../rapor-format/types'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
  useAuthSession: () => ({ hasPermission: () => true }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const samplePrintData: RaporPrintDataDto = {
  classroomId: 'cls-1',
  semesterId: 'sem-1',
  isEvenSemester: false,
  school: { name: 'MTs Persis 241', addressLines: ['Garut'] },
  settings: { printPlace: 'Garut', printDate: '2026-12-19', conductScale: [] },
  signers: {
    homeroom: { numberLabel: 'NUPTK', name: 'Wali Kelas' },
    principal: { numberLabel: 'NUPTK', name: 'Kepala Madrasah' },
  },
  students: [
    {
      enrollmentId: 'enr-1',
      studentName: 'Ahmad Fauzi',
      studentNis: '241001',
      studentNisn: '0012345678',
      classCode: '7A',
      className: '7A',
      classSize: 1,
      semesterLabel: '1 (Ganjil)',
      semesterName: 'Ganjil',
      academicYearName: '2026/2027',
      isDraft: false,
      subjects: [],
      unscoredSubjects: [],
      total: 0,
      average: null,
      rank: null,
      personality: [],
      cocurriculars: [],
      extracurriculars: [],
      achievements: [],
      absence: { sickDays: 0, excusedDays: 0, absentDays: 0 },
    },
  ],
}

function makeFakeTab(): printModule.PrintWindowLike {
  return {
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
}

describe('PrintRaporView', () => {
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
    vi.spyOn(homeroomApi, 'getData').mockResolvedValue({
      classroomId: 'cls-1',
      semesterId: 'sem-1',
      isEvenSemester: false,
      isLocked: false,
      cocurricularActivityCount: 0,
      students: [
        {
          enrollmentId: 'enr-1',
          studentName: 'Ahmad Fauzi',
          studentNis: '241001',
          studentNisn: '0012345678',
          gender: 'MALE',
          birthPlace: 'Garut',
          birthDate: '2012-03-04',
          extracurriculars: [],
          cocurriculars: [],
          parentContacts: [],
          achievements: [],
          sickDays: 0,
          excusedDays: 0,
          absentDays: 0,
        },
      ],
    })
  })

  it('prints class rapor with paginateRaporDocument and closes tab on fetch error', async () => {
    const fakeTab = makeFakeTab()
    vi.spyOn(printModule, 'openPrintTab').mockReturnValue(fakeTab)
    const writeSpy = vi
      .spyOn(printModule, 'writeAndPrintHtml')
      .mockResolvedValue(undefined)
    const closeSpy = vi
      .spyOn(printModule, 'closePrintTab')
      .mockImplementation(() => undefined)
    const classDataSpy = vi
      .spyOn(raporFormatApi, 'getClassData')
      .mockResolvedValueOnce(samplePrintData)
      .mockRejectedValueOnce(new Error('network error'))

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    const Host = defineComponent({
      setup: () => () => h(TooltipProvider, null, () => h(PrintRaporView)),
    })
    const wrapper = mount(Host, {
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
        stubs: {
          DropdownMenu: { template: '<div><slot /></div>' },
          DropdownMenuTrigger: { template: '<div><slot /></div>' },
          DropdownMenuContent: { template: '<div><slot /></div>' },
          DropdownMenuItem: {
            template:
              '<button type="button" @click="$emit(\'click\')"><slot /></button>',
          },
        },
      },
    })
    await flushPromises()

    expect(wrapper.text()).toContain('Ahmad Fauzi')

    const raporItem = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Rapor')
    expect(raporItem).toBeDefined()
    await raporItem?.trigger('click')
    await flushPromises()

    expect(classDataSpy).toHaveBeenCalledWith('cls-1', 'sem-1', 'rapor')
    expect(writeSpy).toHaveBeenCalledWith(
      fakeTab,
      expect.stringContaining('Ahmad Fauzi'),
      { afterWrite: printModule.paginateRaporDocument },
    )

    const identitasItem = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Identitas')
    await identitasItem?.trigger('click')
    await flushPromises()

    expect(classDataSpy).toHaveBeenCalledWith('cls-1', 'sem-1', 'identitas')
    expect(closeSpy).toHaveBeenCalledWith(fakeTab)
  })
})
