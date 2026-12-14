// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { academicYearApi } from '@/features/academic/academic-year'
import { curriculumApi } from '@/features/academic/curriculum'
import { gradeAcademicYearApi } from '../api/gradeAcademicYearApi'
import GradeCurriculumAssignments from './GradeCurriculumAssignments.vue'

describe('GradeCurriculumAssignments permission gating', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
  })

  it('does not fetch grade-academic-years or curricula when curricula.read is missing', async () => {
    const auth = useAuthStore()
    auth.setUser({
      id: 'u-1',
      identifier: 'staff',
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
