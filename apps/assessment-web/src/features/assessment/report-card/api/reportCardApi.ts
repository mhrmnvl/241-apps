import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { assessmentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  BulkClassroomReportCardRequest,
  BulkGenerateReportCardDto,
  GenerateReportCardRequest,
  MyLearningSummaryDto,
  PublishClassReportCardDto,
  ReportCardListResult,
  ReportCardQueryParams,
  ReportCardDetailDto,
  ReportCardDto,
  ReportCardListMeta,
  UnpublishClassReportCardDto,
  UpdateReportCardRequest,
} from '../types'

async function fetchAllReportCards(
  fetchPage: (page: number, limit: number) => Promise<ReportCardListResult>,
) {
  const metas: ReportCardListMeta[] = []
  const data = await fetchAllPages(async (page, limit) => {
    const result = await fetchPage(page, limit)
    metas.push(result.meta)
    return result
  })
  return { data, meta: metas[0] }
}

export const reportCardApi = {
  getReportCards: (
    params?: ReportCardQueryParams,
  ): Promise<ReportCardListResult> =>
    unwrapPage<ReportCardDto, ReportCardListMeta>(
      assessmentClient.GET('/student-report-cards', {
        params: { query: params },
      }),
    ),

  listAllReportCards: (
    params?: Omit<ReportCardQueryParams, 'page' | 'limit'>,
  ) =>
    fetchAllReportCards((page, limit) =>
      reportCardApi.getReportCards({ ...params, page, limit }),
    ),

  getMine: (params?: ReportCardQueryParams): Promise<ReportCardListResult> =>
    unwrapPage<ReportCardDto, ReportCardListMeta>(
      assessmentClient.GET('/student-report-cards/me', {
        params: { query: params },
      }),
    ),

  listAllMine: () =>
    fetchAllReportCards((page, limit) =>
      reportCardApi.getMine({ page, limit }),
    ),

  getReportCardDetail: (id: string): Promise<ReportCardDetailDto> =>
    unwrap(
      assessmentClient.GET('/student-report-cards/{id}/detail', {
        params: { path: { id } },
      }),
    ),

  getMyReportCardDetail: (id: string): Promise<ReportCardDetailDto> =>
    unwrap(
      assessmentClient.GET('/student-report-cards/me/{id}/detail', {
        params: { path: { id } },
      }),
    ),

  getMyLearningSummary: (): Promise<MyLearningSummaryDto> =>
    unwrap(assessmentClient.GET('/student-report-cards/me/learning-summary')),

  generateReportCard: (
    payload: GenerateReportCardRequest,
  ): Promise<ReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/generate', {
        body: payload,
      }),
    ),

  bulkGenerateReportCard: (
    payload: BulkClassroomReportCardRequest,
  ): Promise<BulkGenerateReportCardDto> =>
    unwrap(
      assessmentClient.POST('/student-report-cards/generate/bulk', {
        body: payload,
      }),
    ),

  updateReportCard: (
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

  publishReportCard: (id: string): Promise<ReportCardDto> =>
    unwrap(
      assessmentClient.PATCH('/student-report-cards/{id}/publish', {
        params: { path: { id } },
      }),
    ),

  deleteReportCard: (id: string): Promise<void> =>
    unwrap(
      assessmentClient.DELETE('/student-report-cards/{id}', {
        params: { path: { id } },
      }),
    ),
}
