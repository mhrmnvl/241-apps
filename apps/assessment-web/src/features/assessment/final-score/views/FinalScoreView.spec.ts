// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import FinalScoreView from './FinalScoreView.vue'
import { finalScoreApi } from '../api/finalScoreApi'
import { rdmApi } from '../../rdm'
import { semesterApi } from '@/features/lookup/semester'
import * as printModule from '@/shared/print'
import type { ClassFinalScoresDto, SubjectFinalScorePrintDto } from '../types'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
  useAuthSession: () => ({ hasPermission: () => true }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const firstSubject: ClassFinalScoresDto['subjects'][number] = {
  subjectId: 'sub-1',
  name: 'Matematika',
  code: 'MTK',
  passingScore: 75,
  canEditManual: true,
  submissionStatus: 'OUTDATED',
  teachingAssignmentId: 'ta-1',
  submission: null,
  students: [
    {
      enrollmentId: 'enr-1',
      studentName: 'Ahmad Fauzi',
      studentNis: '241001',
      studentNisn: '0012345678',
      sumatif: 85,
      sas: 90,
      score: 87,
      predicate: 'B',
      isComplete: true,
      manualScore: null,
      calculatedScore: 87,
      weights: { sumatif: 60, sas: 40 },
      items: [
        {
          name: 'UH 1',
          type: 'DAILY',
          score: 85,
          maxScore: 100,
          value: 85,
          adjusted: false,
        },
      ],
    },
  ],
}

const sampleClassScores: ClassFinalScoresDto = {
  classroomId: 'cls-1',
  semesterId: 'sem-1',
  className: '7A',
  academicYearName: '2026/2027',
  semesterName: 'Ganjil',
  isLocked: false,
  school: {
    name: 'MTs Persis 241',
    addressLines: ['Garut'],
  },
  subjects: [firstSubject],
}

const sampleSubjectPrint: SubjectFinalScorePrintDto = {
  classroomId: 'cls-1',
  semesterId: 'sem-1',
  className: '7A',
  academicYearName: '2026/2027',
  semesterName: 'Ganjil',
  isLocked: false,
  school: sampleClassScores.school,
  subject: firstSubject,
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const Host = defineComponent({
    setup: () => () => h(TooltipProvider, null, () => h(FinalScoreView)),
  })
  return mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: {
        DialogPortal: { template: '<div><slot /></div>' },
        AlertDialogPortal: { template: '<div><slot /></div>' },
      },
    },
  })
}

describe('FinalScoreView', () => {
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
    vi.spyOn(finalScoreApi, 'getClassrooms').mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        name: 'Kelas 7A',
        gradeId: 'grd-1',
        gradeName: 'VII',
        gradeLevel: 7,
      },
    ])
    vi.spyOn(finalScoreApi, 'getClassroom').mockResolvedValue(sampleClassScores)
    vi.spyOn(rdmApi, 'getAccount').mockResolvedValue({
      configured: false,
      username: null,
      verifiedAt: null,
    })
  })

  it('saves manual score override and submits to homeroom', async () => {
    const saveSpy = vi
      .spyOn(finalScoreApi, 'saveManual')
      .mockResolvedValue(undefined)
    const submitSpy = vi
      .spyOn(finalScoreApi, 'submit')
      .mockResolvedValue({ submittedAt: '2026-12-10T10:00:00Z' })

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('Ahmad Fauzi')

    const editBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Ubah')
    await editBtn?.trigger('click')
    await flushPromises()

    const manualInput = wrapper.find(
      'input[aria-label="Nilai ubah Ahmad Fauzi"]',
    )
    await manualInput.setValue('92')
    const saveBtn = wrapper
      .findAll('button')
      .find((b) => b.text().trim() === 'Simpan')
    await saveBtn?.trigger('click')
    await flushPromises()

    expect(saveSpy).toHaveBeenCalledWith(
      'cls-1',
      'sub-1',
      [{ enrollmentId: 'enr-1', score: 92 }],
      'sem-1',
    )

    const sendBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Kirim ke Wali Kelas'))
    await sendBtn?.trigger('click')
    await flushPromises()

    const confirmBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Ya, Kirim'))
    await confirmBtn?.trigger('click')
    await flushPromises()

    expect(submitSpy).toHaveBeenCalledWith('cls-1', 'sub-1', 'sem-1')
  })

  it('prints subject final score HTML and closes print tab on fetch error', async () => {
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
    vi.spyOn(printModule, 'openPrintTab').mockReturnValue(fakeTab)
    const buildSpy = vi.spyOn(printModule, 'buildFinalScoreHtml')
    const writeSpy = vi
      .spyOn(printModule, 'writeAndPrintHtml')
      .mockResolvedValue(undefined)
    const closeSpy = vi
      .spyOn(printModule, 'closePrintTab')
      .mockImplementation(() => undefined)
    const getSubjectSpy = vi
      .spyOn(finalScoreApi, 'getSubject')
      .mockResolvedValueOnce(sampleSubjectPrint)
      .mockRejectedValueOnce(new Error('network error'))

    const wrapper = mountView()
    await flushPromises()

    const printBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Cetak'))
    await printBtn?.trigger('click')
    await flushPromises()

    expect(getSubjectSpy).toHaveBeenCalledWith('cls-1', 'sub-1', 'sem-1')
    expect(buildSpy).toHaveBeenCalledWith(sampleSubjectPrint)
    expect(writeSpy).toHaveBeenCalledWith(
      fakeTab,
      expect.stringContaining('Ahmad Fauzi'),
    )

    await printBtn?.trigger('click')
    await flushPromises()
    expect(closeSpy).toHaveBeenCalledWith(fakeTab)
  })
})
