import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  DocumentReviewDto,
  DocumentReviewMetaDto,
  DocumentReviewQueueQuery,
  DocumentReviewRowDto,
  DocumentReviewSendDto,
  ReviewDocumentDto,
  SaveDocumentDecisionRequest,
  SendDocumentReviewRequest,
} from '../types'

export async function getDocumentReviewQueue(
  query: DocumentReviewQueueQuery = {},
) {
  return unwrapPage<DocumentReviewRowDto, DocumentReviewMetaDto>(
    admissionClient.GET('/admissions/document-reviews', {
      params: { query },
    }),
  )
}

export async function getDocumentReviewDetail(
  applicationId: string,
): Promise<DocumentReviewDto> {
  return unwrap(
    admissionClient.GET('/admissions/document-reviews/{applicationId}', {
      params: { path: { applicationId } },
    }),
  )
}

export async function saveDocumentDecision(
  applicationId: string,
  documentId: string,
  body: SaveDocumentDecisionRequest,
): Promise<ReviewDocumentDto> {
  return unwrap(
    admissionClient.PATCH(
      '/admissions/document-reviews/{applicationId}/documents/{documentId}',
      {
        params: { path: { applicationId, documentId } },
        body,
      },
    ),
  )
}

export async function sendDocumentReview(
  applicationId: string,
  body: SendDocumentReviewRequest,
): Promise<DocumentReviewSendDto> {
  return unwrap(
    admissionClient.POST('/admissions/document-reviews/{applicationId}/send', {
      params: { path: { applicationId } },
      body,
    }),
  )
}
