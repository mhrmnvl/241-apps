import { assessmentClient, unwrap } from '@/shared/api/clients'
import type { ExamImportPreview, ExamImportResult } from '../types'

export const examItemImportApi = {
  async listTitles(teachingAssignmentId: string): Promise<string[]> {
    const data = await unwrap(
      assessmentClient.GET('/exam-item-imports/titles', {
        params: { query: { teachingAssignmentId } },
      }),
    )
    return data.titles
  },

  preview: (
    teachingAssignmentId: string,
    examTitle: string,
  ): Promise<ExamImportPreview> =>
    unwrap(
      assessmentClient.POST('/exam-item-imports/preview', {
        body: { teachingAssignmentId, examTitle },
      }),
    ),

  apply: (
    teachingAssignmentId: string,
    examTitle: string,
  ): Promise<ExamImportResult> =>
    unwrap(
      assessmentClient.POST('/exam-item-imports/apply', {
        body: { teachingAssignmentId, examTitle },
      }),
    ),
}
