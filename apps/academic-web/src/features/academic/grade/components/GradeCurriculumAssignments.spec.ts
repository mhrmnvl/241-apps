// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { Select } from '@mts241alikhlash/ui/select'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicYearApi } from '@/features/academic/academic-year'
import { curriculumApi } from '@/features/academic/curriculum'
import { gradeAcademicYearApi } from '../api/gradeAcademicYearApi'
import GradeCurriculumAssignments from './GradeCurriculumAssignments.vue'
import GradeFormDialog from './GradeFormDialog.vue'

const grade = { id: 'grade-1', name: 'VII', level: 7, isActive: true }
const years = [
  { id: 'current', name: '2026/2027', startYear: 2026, isActive: true },
  { id: 'previous', name: '2025/2026', startYear: 2025, isActive: false },
]

async function openGradeDialog() {
  useAuthStore().setUser({
    id: 'u-1',
    username: 'staff',
    isActive: true,
    name: 'Staf',
    roles: [],
    permissions: ['academic-years.read', 'curricula.read', 'curricula.update'],
  })
  vi.spyOn(academicYearApi, 'list').mockResolvedValue(years)
  vi.spyOn(gradeAcademicYearApi, 'list').mockResolvedValue([])
  const list = vi.spyOn(curriculumApi, 'list').mockImplementation((id) => {
    const academicYear = years.find((year) => year.id === (id ?? 'current'))
    return Promise.resolve(
      academicYear
        ? [
            {
              id: `curriculum-${academicYear.id}`,
              name: `Kurikulum ${academicYear.name}`,
              academicYear,
              academicYearId: academicYear.id,
              isActive: true,
              _count: { gradeAcademicYears: 0 },
            },
          ]
        : [],
    )
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(GradeFormDialog, {
    props: { editData: grade, open: true },
    global: { plugins: [[VueQueryPlugin, { queryClient }]] },
  })
  await flushPromises()
  return { wrapper, list }
}

function footerSubmit() {
  document
    .querySelector<HTMLButtonElement>('[role="dialog"] button[type="submit"]')
    ?.click()
  return flushPromises()
}

describe('GradeCurriculumAssignments permission gating', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('loads each year’s curriculum options in its own year scope', async () => {
    const { wrapper, list } = await openGradeDialog()
    try {
      expect(list.mock.calls).toEqual([['current'], ['previous']])
    } finally {
      wrapper.unmount()
    }
  })

  it('saves from the footer and preserves the choice after rejection', async () => {
    const { wrapper } = await openGradeDialog()
    const assign = vi
      .spyOn(gradeAcademicYearApi, 'assign')
      .mockRejectedValueOnce({
        response: {
          status: 400,
          data: {
            code: 'CURRICULUM_FROM_OTHER_YEAR',
            message: 'Curriculum belongs to a different academic year',
          },
        },
      })
    try {
      const assignments = wrapper.getComponent(GradeCurriculumAssignments)
      assignments
        .getComponent(Select)
        .vm.$emit('update:modelValue', 'curriculum-current')
      await flushPromises()
      await footerSubmit()
      expect(assign).toHaveBeenCalledWith({
        gradeId: 'grade-1',
        academicYearId: 'current',
        curriculumId: 'curriculum-current',
      })
      expect(wrapper.emitted('submit')).toBeUndefined()
      expect(
        document.querySelector('[role="dialog"] [role="alert"]')?.textContent,
      ).toContain('Kurikulum harus berasal dari tahun ajaran yang sama.')
      expect(assignments.getComponent(Select).props('modelValue')).toBe(
        'curriculum-current',
      )
      expect(
        Array.from(document.querySelectorAll('[role="dialog"] button')).filter(
          (button) => button.textContent?.trim() === 'Simpan',
        ),
      ).toHaveLength(1)
      const [academicYear] = years
      assign.mockResolvedValueOnce({
        id: 'assignment',
        gradeId: grade.id,
        grade,
        academicYearId: academicYear.id,
        academicYear,
        curriculumId: 'curriculum-current',
        curricula: { id: 'curriculum-current', name: 'Kurikulum 2026/2027' },
      })
      await footerSubmit()
      expect(assign).toHaveBeenCalledTimes(2)
      expect(wrapper.emitted('submit')).toEqual([
        [{ level: 7, name: 'VII', isActive: true }],
      ])
    } finally {
      wrapper.unmount()
    }
  })

  it('does not fetch grade-academic-years or curricula when curricula.read is missing', async () => {
    const auth = useAuthStore()
    auth.setUser({
      id: 'u-1',
      username: 'staff',
      isActive: true,
      name: 'Staf',
      roles: [],
      permissions: ['classrooms.read', 'classrooms.update'],
    })

    const listAssignments = vi.spyOn(gradeAcademicYearApi, 'list')
    const listCurricula = vi.spyOn(curriculumApi, 'list')
    const listYears = vi.spyOn(academicYearApi, 'list')

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(GradeCurriculumAssignments, {
      props: { gradeId: 'grade-1', open: true },
      global: { plugins: [[VueQueryPlugin, { queryClient }]] },
    })

    await flushPromises()

    expect(listAssignments).not.toHaveBeenCalled()
    expect(listCurricula).not.toHaveBeenCalled()
    expect(listYears).not.toHaveBeenCalled()
    expect(
      wrapper
        .find('[data-testid="grade-curriculum-permission-notice"]')
        .exists(),
    ).toBe(true)
  })
})
