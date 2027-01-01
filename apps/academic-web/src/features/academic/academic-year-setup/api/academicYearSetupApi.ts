import { academicClient, unwrap } from '@/shared/api/clients'
import type { Setup, CopyRequest, CopyResult } from '../types'

export const academicYearSetupApi = {
  status: (id: string, sourceAcademicYearId: string) =>
    unwrap<Setup>(
      academicClient.GET('/academic-years/{id}/setup', {
        params: { path: { id }, query: { sourceAcademicYearId } },
      }),
    ),
  copy: (id: string, body: CopyRequest) =>
    unwrap<CopyResult>(
      academicClient.POST('/academic-years/{id}/setup/copies', {
        params: { path: { id } },
        body,
      }),
    ),
}
