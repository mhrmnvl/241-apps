import { academicClient, unwrap } from '@/shared/api/clients'
import type { Extracurricular, SaveExtracurricularPayload } from '../types'

export const extracurricularApi = {
  list(semesterId: string): Promise<Extracurricular[]> {
    return unwrap<Extracurricular[]>(
      academicClient.GET('/extracurriculars', {
        params: { query: { semesterId } },
      }),
    )
  },

  create(body: SaveExtracurricularPayload): Promise<Extracurricular> {
    return unwrap<Extracurricular>(
      academicClient.POST('/extracurriculars', { body }),
    )
  },

  update(
    id: string,
    body: SaveExtracurricularPayload,
  ): Promise<Extracurricular> {
    return unwrap<Extracurricular>(
      academicClient.PATCH('/extracurriculars/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string): Promise<void> {
    return unwrap<void>(
      academicClient.DELETE('/extracurriculars/{id}', {
        params: { path: { id } },
      }),
    )
  },

  members(id: string, semesterId: string): Promise<string[]> {
    return unwrap<string[]>(
      academicClient.GET('/extracurriculars/{id}/members', {
        params: { path: { id }, query: { semesterId } },
      }),
    )
  },

  saveMembers(
    id: string,
    semesterId: string,
    enrollmentIds: string[],
    expectedEnrollmentIds: string[],
  ): Promise<string[]> {
    return unwrap<string[]>(
      academicClient.PUT('/extracurriculars/{id}/members', {
        params: { path: { id }, query: { semesterId } },
        body: { enrollmentIds, expectedEnrollmentIds },
      }),
    )
  },
}
