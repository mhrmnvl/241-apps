import {
  academicClient,
  studentClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  CopyClassroomsPayload,
  CopyClassroomsResult,
  CreateSemesterPayload,
  GenerateRecommendationPayload,
  PromotionClassroom,
  PromotionPayload,
  PromotionPreviewResponse,
  PromotionRecommendationResponse,
  PromotionResult,
  RolloverSemesterPayload,
  RolloverSummary,
  Semester,
  UpdateSemesterPayload,
} from '../types'

export const semesterApi = {
  list: (): Promise<Semester[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<Semester>(
        academicClient.GET('/semesters', {
          params: { query: { page, limit } },
        }),
      ),
    ),

  getById: (id: string): Promise<Semester> =>
    unwrap<Semester>(
      academicClient.GET('/semesters/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateSemesterPayload): Promise<Semester> =>
    unwrap<Semester>(academicClient.POST('/semesters', { body })),

  update: (id: string, body: UpdateSemesterPayload): Promise<Semester> =>
    unwrap<Semester>(
      academicClient.PATCH('/semesters/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/semesters/{id}', {
        params: { path: { id } },
      }),
    ),

  activate: (id: string): Promise<Semester> =>
    unwrap<Semester>(
      academicClient.PATCH('/semesters/{id}/activate', {
        params: { path: { id } },
      }),
    ),

  deactivate: (id: string): Promise<Semester> =>
    unwrap<Semester>(
      academicClient.PATCH('/semesters/{id}/deactivate', {
        params: { path: { id } },
      }),
    ),

  rollover: (body: RolloverSemesterPayload): Promise<RolloverSummary> =>
    unwrap<RolloverSummary>(
      academicClient.POST('/semester-rollovers', { body }),
    ),

  listClassroomsByAcademicYear: (
    academicYearId: string,
  ): Promise<PromotionClassroom[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<PromotionClassroom>(
        academicClient.GET('/classrooms', {
          params: { query: { academicYearId, page, limit } },
        }),
      ),
    ),

  copyClassrooms: (
    body: CopyClassroomsPayload,
  ): Promise<CopyClassroomsResult> =>
    unwrap<CopyClassroomsResult>(
      academicClient.POST('/classrooms/copy', { body }),
    ),

  recommendPromotions: (
    body: GenerateRecommendationPayload,
  ): Promise<PromotionRecommendationResponse> =>
    unwrap<PromotionRecommendationResponse>(
      studentClient.POST('/student-promotions/recommend', { body }),
    ),

  previewPromotions: (
    body: PromotionPayload,
  ): Promise<PromotionPreviewResponse> =>
    unwrap<PromotionPreviewResponse>(
      studentClient.POST('/student-promotions/preview', { body }),
    ),

  executePromotions: (body: PromotionPayload): Promise<PromotionResult> =>
    unwrap<PromotionResult>(
      studentClient.POST('/student-promotions', { body }),
    ),
}
