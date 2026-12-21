import {
  assessmentClient,
  unwrap,
  unwrapPage,
  unwrapVoid,
} from '@/shared/api/clients'
import type {
  BulkClassroomReportCardRequest,
  BulkGenerateReportCardDto,
  GenerateReportCardRequest,
  MyLearningSummaryDto,
  PublishClassReportCardDto,
  RaporListResult,
  RaporQueryParams,
  ReportCardDetailDto,
  ReportCardDto,
  ReportCardListMeta,
  UnpublishClassReportCardDto,
  UpdateReportCardRequest,
} from '../types'

async function fetchAllRapors(
  fetchPage: (page: number, limit: number) => Promise<RaporListResult>,
): Promise<RaporListResult> {
  const limit = 100
  const first = await fetchPage(1, limit)
  const items = [...first.data]
  const totalPages = Math.min(50, Math.ceil(first.meta.total / limit))
  for (let page = 2; page <= totalPages; page += 1) {
    const next = await fetchPage(page, limit)
    items.push(...next.data)
  }
  return { data: items, meta: first.meta }
}

export const raporApi = {
  getRapors: (params?: RaporQueryParams): Promise<RaporListResult> =>
    unwrapPage<ReportCardDto, ReportCardListMeta>(
      assessmentClient.GET('/student-report-cards', {
        params: { query: params },
      }),
    ),

  listAllRapors: (params?: Omit<RaporQueryParams, 'page' | 'limit'>) =>
    fetchAllRapors((page, limit) =>
      raporApi.getRapors({ ...params, page, limit }),
    ),

  getMine: (params?: RaporQueryParams): Promise<RaporListResult> =>
    unwrapPage<ReportCardDto, ReportCardListMeta>(
      assessmentClient.GET('/student-report-cards/me', {
        params: { query: params },
      }),
    ),

  listAllMine: () =>
    fetchAllRapors((page, limit) => raporApi.getMine({ page, limit })),

  getRaporDetail: (id: string): Promise<ReportCardDetailDto> =>
    unwrap(
      assessmentClient.GET('/student-report-cards/{id}/detail', {
        params: { path: { id } },
      }),
    ),

  getMyRaporDetail: (id: string): Promise<ReportCardDetailDto> =>
    unwrap(
      assessmentClient.GET('/student-report-cards/me/{id}/detail', {
        params: { path: { id } },
      }),
    ),

  getMyLearningSummary: (): Promise<MyLearningSummaryDto> =>
    unwrap(assessmentClient.GET('/student-report-cards/me/learning-summary')),

  generateRapor: (payload: GenerateReportCardRequest): Promise<ReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/generate', {
        body: payload,
      }),
    ),

  bulkGenerateRapor: (
    payload: BulkClassroomReportCardRequest,
  ): Promise<BulkGenerateReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/generate/bulk', {
        body: payload,
      }),
    ),

  updateRapor: (
    id: string,
    payload: UpdateReportCardRequest,
  ): Promise<ReportCardDto> =>
    unwrap(
      assessmentClient.PATCH('/student-report-cards/{id}', {
        params: { path: { id } },
        body: payload,
      }),
    ),

  publishClass: (
    payload: BulkClassroomReportCardRequest,
  ): Promise<PublishClassReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/publish/bulk', {
        body: payload,
      }),
    ),

  unpublishClass: (
    payload: BulkClassroomReportCardRequest,
  ): Promise<UnpublishClassReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/unpublish/bulk', {
        body: payload,
      }),
    ),

  publishRapor: (id: string): Promise<ReportCardDto> =>
    unwrap(
      assessmentClient.PATCH('/student-report-cards/{id}/publish', {
        params: { path: { id } },
      }),
    ),

  deleteRapor: (id: string): Promise<void> =>
    unwrapVoid(
      assessmentClient.DELETE('/student-report-cards/{id}', {
        params: { path: { id } },
      }),
    ),
}
