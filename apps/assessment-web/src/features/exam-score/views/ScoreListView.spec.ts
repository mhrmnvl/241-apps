// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { classroomApi } from '@/features/lookup/classroom/api/classroomApi'
import { semesterApi } from '@/features/lookup/semester/api/semesterApi'
import { studentApi } from '@/features/lookup/student/api/studentApi'
import { subjectApi } from '@/features/lookup/subject/api/subjectApi'
import { examScoreApi } from '../api/examScoreApi'
import ScoreListView from './ScoreListView.vue'

const granted = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...perms: string[]) => perms.some((perm) => granted.has(perm)),
  }),
  useAuthSession: () => ({
    hasPermission: (perm: string) => granted.has(perm),
  }),
  useSsoApps: () => ({
    apps: { value: [] },
    load: vi.fn(),
  }),
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}))

vi.mock('@/features/lookup/semester/api/semesterApi', () => ({
  semesterApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/classroom/api/classroomApi', () => ({
  classroomApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/subject/api/subjectApi', () => ({
  subjectApi: { listAll: vi.fn() },
}))

vi.mock('@/features/lookup/student/api/studentApi', () => ({
  studentApi: { listAll: vi.fn() },
}))

vi.mock('../api/examScoreApi', () => ({
  examScoreApi: {
    listAllScores: vi.fn(),
    getAdjustments: vi.fn(),
    saveAdjustments: vi.fn(),
  },
}))

const mockedSemesters = vi.mocked(semesterApi.listAll)
const mockedClassrooms = vi.mocked(classroomApi.listAll)
const mockedSubjects = vi.mocked(subjectApi.listAll)
const mockedStudents = vi.mocked(studentApi.listAll)
const mockedScores = vi.mocked(examScoreApi.listAllScores)
const mockedAdjustments = vi.mocked(examScoreApi.getAdjustments)
const mockedSaveAdjustments = vi.mocked(examScoreApi.saveAdjustments)

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ScoreListView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: { teleport: true },
    },
  })
}

describe('ScoreListView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    granted.clear()
    mockedScores.mockResolvedValue([
      {
        id: 'es-1',
        examSessionId: 'sess-1',
        enrollmentId: 'enr-1',
        studentId: 'stu-1',
        studentName: 'Ahmad Fauzi',
        studentNis: '241001',
        studentGender: 'MALE',
        subjectId: '11111111-1111-1111-1111-111111111111',
        gradeId: '22222222-2222-2222-2222-222222222222',
        classroomId: 'cls-1',
        classroomName: '7A',
        semesterId: 'sem-1',
        examTitle: 'ASAS',
        eventId: 'ev-1',
        eventName: 'ASAS Ganjil',
        examType: 'FINAL',
        rawScore: 84,
        maxScore: 100,
        score: 84,
        gradedAt: '2026-01-01T00:00:00Z',
      },
    ])
    mockedAdjustments.mockResolvedValue({
      canEdit: true,
      rows: [],
    })
    mockedSaveAdjustments.mockResolvedValue(undefined)
  })

  it('derives fallback filter options from ExamScoreDto and skips unauthorized lookups when permissions are absent', async () => {
    granted.add('exam-scores.read')

    const wrapper = mountView()
    await flushPromises()

    expect(mockedSemesters).not.toHaveBeenCalled()
    expect(mockedClassrooms).not.toHaveBeenCalled()
    expect(mockedSubjects).not.toHaveBeenCalled()
    expect(mockedStudents).not.toHaveBeenCalled()

    expect(mockedScores).toHaveBeenCalledWith({})
    expect(wrapper.text()).toContain('Ahmad Fauzi')
    expect(wrapper.text()).toContain('84')
    expect(wrapper.text()).toContain('Sebagian data referensi')
  })

  it('edits and saves exam score adjustments via 204 endpoint', async () => {
    granted.add('exam-scores.read')
    granted.add('semesters.read')
    granted.add('classrooms.read')
    granted.add('subjects.read')
    granted.add('students.read')
    mockedSemesters.mockResolvedValue([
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
    mockedClassrooms.mockResolvedValue([
      {
        id: 'cls-1',
        code: '7A',
        displayName: '7A',
        academicYearId: 'ay-1',
        academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
        gradeId: '22222222-2222-2222-2222-222222222222',
        grade: {
          id: '22222222-2222-2222-2222-222222222222',
          level: 7,
          name: 'Kelas 7',
          isActive: true,
        },
        capacity: 30,
        isActive: true,
        classroomSupervisors: [],
      },
    ])
    mockedSubjects.mockResolvedValue([
      {
        id: '11111111-1111-1111-1111-111111111111',
        code: 'MTK',
        name: 'Matematika',
        _count: { teachingAssignments: 1 },
        teachingAssignments: [],
      },
    ])
    mockedStudents.mockResolvedValue([])

    const wrapper = mountView()
    await flushPromises()

    const editBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Ubah')
    expect(editBtn).toBeDefined()
    await editBtn!.trigger('click')
    await flushPromises()

    const scoreInput = wrapper.find('input[inputmode="numeric"]')
    expect(scoreInput.exists()).toBe(true)
    await scoreInput.setValue('91')

    const saveBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().trim() === 'Simpan')
    expect(saveBtn).toBeDefined()
    await saveBtn!.trigger('click')
    await flushPromises()

    expect(mockedSaveAdjustments).toHaveBeenCalledWith(
      {
        classroomId: 'cls-1',
        subjectId: '11111111-1111-1111-1111-111111111111',
        semesterId: 'sem-1',
        examTitle: 'ASAS',
        eventName: 'ASAS Ganjil',
        examType: 'FINAL',
      },
      [{ studentId: 'stu-1', adjustedScore: 91 }],
    )
  })
})
