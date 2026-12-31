// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { AppCombobox } from '@mts241alikhlash/ui'
import { curriculumApi } from '@/features/academic/curriculum'
import { curriculumSubjectApi } from '@/features/academic/curriculum-subject'
import { gradeAcademicYearApi } from '@/features/academic/grade'
import TeachingAssignmentFormDialog from './TeachingAssignmentFormDialog.vue'

it('intersects the semester’s grade curricula and clears an incompatible subject', async () => {
  const year = { id: 'past', name: '2025/2026', isActive: false }
  const grades = [7, 8, 9].map((level) => ({
    id: `grade-${level}`,
    level,
    name: String(level),
    isActive: true,
  }))
  const curr = (id: string) => ({
    id,
    name: id,
    academicYearId: year.id,
    isActive: true,
  })
  const math = { id: 'math', name: 'Matematika' }
  const history = { id: 'history', name: 'Sejarah' }
  const list = vi.spyOn(gradeAcademicYearApi, 'list').mockResolvedValue(
    grades
      .filter((grade) => grade.level < 9)
      .map((grade) => ({
        id: grade.id,
        gradeId: grade.id,
        grade,
        academicYearId: year.id,
        academicYear: year,
        curriculumId: grade.id,
        curricula: curr(grade.id),
      })),
  )
  vi.spyOn(curriculumApi, 'list').mockResolvedValue([
    {
      ...curr('active'),
      academicYear: year,
      _count: { gradeAcademicYears: 0 },
    },
  ])
  vi.spyOn(curriculumSubjectApi, 'list').mockImplementation((id) =>
    Promise.resolve(
      (id === 'grade-8' ? [math] : [math, history]).map((subject) => ({
        id: subject.id,
        subjectId: subject.id,
        subject,
        curriculumId: id,
        curriculum: curr(id),
        hoursPerWeek: 1,
        passingScore: 70,
      })),
    ),
  )
  const pinia = createPinia()
  setActivePinia(pinia)
  useAuthStore().setUser({
    id: 'officer',
    username: 'officer',
    isActive: true,
    name: 'Staf',
    roles: [],
    permissions: ['curricula.read', 'curriculum-subjects.read'],
  })
  const type = { id: 'type', name: 'Ganjil', code: 'ODD' as const, sequence: 1 }
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(TeachingAssignmentFormDialog, {
    props: {
      open: true,
      employees: [],
      canReadEmployees: true,
      classrooms: grades.map((grade) => ({
        id: grade.id,
        code: grade.name,
        displayName: grade.name,
        gradeId: grade.id,
        grade,
        academicYearId: year.id,
        academicYear: year,
        capacity: 30,
        classroomSupervisors: [],
        isActive: true,
      })),
      semesters: [
        {
          id: 'term',
          academicYearId: year.id,
          academicYear: year,
          typeId: type.id,
          type,
          isActive: false,
        },
      ],
    },
    global: { plugins: [pinia, [VueQueryPlugin, { queryClient }]] },
  })
  try {
    await flushPromises()
    const field = (label: string) =>
      wrapper
        .findAllComponents(AppCombobox)
        .find((item) => item.props('placeholder') === label)
    const boxes = document.querySelectorAll<HTMLButtonElement>(
      '[role="dialog"] [role="checkbox"]',
    )
    field('Pilih Semester')?.vm.$emit('update:modelValue', 'term')
    boxes[0]?.click()
    await flushPromises()
    field('Pilih Mata Pelajaran')?.vm.$emit('update:modelValue', 'history')
    await flushPromises()
    boxes[1]?.click()
    await flushPromises()
    expect(field('Pilih Mata Pelajaran')?.props('options')).toEqual([
      { value: 'math', label: 'Matematika' },
    ])
    expect(field('Pilih Mata Pelajaran')?.props('modelValue')).toBe('')
    expect(list).toHaveBeenCalledWith('past')
    for (const box of boxes) {
      box.click()
      await flushPromises()
    }
    expect(field('Pilih Mata Pelajaran')?.props('options')).toEqual([
      { value: 'math', label: 'Matematika' },
      { value: 'history', label: 'Sejarah' },
    ])
  } finally {
    wrapper.unmount()
    queryClient.clear()
    vi.restoreAllMocks()
  }
})
