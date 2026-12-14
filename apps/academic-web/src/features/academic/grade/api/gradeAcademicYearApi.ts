import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type { AssignCurriculumPayload, GradeAcademicYear } from '../types'

export const gradeAcademicYearApi = {
  list: async (academicYearId?: string): Promise<GradeAcademicYear[]> => {
    const page = await unwrapPage<GradeAcademicYear>(
      academicClient.GET('/grade-academic-years', {
        params: {
          query: academicYearId ? { academicYearId } : undefined,
        },
      }),
    )
    return page.data
  },

  assign: (body: AssignCurriculumPayload): Promise<GradeAcademicYear> =>
    unwrap<GradeAcademicYear>(
      academicClient.POST('/grade-academic-years', { body }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/grade-academic-years/{id}', {
        params: { path: { id } },
      }),
    ),
}
