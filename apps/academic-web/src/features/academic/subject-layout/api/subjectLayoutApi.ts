import { academicClient, unwrap } from '@/shared/api/clients'
import type { LayoutEntry } from '../layout/layoutRows'

export const subjectLayoutApi = {
  get: (gradeId: string): Promise<LayoutEntry[]> =>
    unwrap<LayoutEntry[]>(
      academicClient.GET('/subject-layouts/{gradeId}', {
        params: { path: { gradeId } },
      }),
    ),

  save: (gradeId: string, entries: LayoutEntry[]): Promise<LayoutEntry[]> =>
    unwrap<LayoutEntry[]>(
      academicClient.PUT('/subject-layouts/{gradeId}', {
        params: { path: { gradeId } },
        body: { entries },
      }),
    ),
}
