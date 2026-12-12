import { admissionClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  DecideLateDocumentRequest,
  LateDocumentMetaDto,
  LateDocumentQuery,
  LateDocumentRowDto,
  LateDocumentSavedDto,
} from '../types'

export async function getLateDocuments(query: LateDocumentQuery = {}) {
  return unwrapPage<LateDocumentRowDto, LateDocumentMetaDto>(
    admissionClient.GET('/admissions/late-documents', {
      params: { query },
    }),
  )
}

export async function uploadLateDocument(
  applicationId: string,
  documentTypeId: string,
  file: File,
): Promise<LateDocumentSavedDto> {
  const formData = new FormData()
  formData.append('file', file)
  return unwrap(
    admissionClient.POST(
      '/admissions/late-documents/{applicationId}/documents/{documentTypeId}',
      {
        params: { path: { applicationId, documentTypeId } },
        body: { file: file.name },
        bodySerializer: () => formData,
      },
    ),
  )
}

export async function decideLateDocument(
  applicationId: string,
  documentId: string,
  body: DecideLateDocumentRequest,
): Promise<LateDocumentSavedDto> {
  return unwrap(
    admissionClient.PATCH(
      '/admissions/late-documents/{applicationId}/documents/{documentId}',
      {
        params: { path: { applicationId, documentId } },
        body,
      },
    ),
  )
}
