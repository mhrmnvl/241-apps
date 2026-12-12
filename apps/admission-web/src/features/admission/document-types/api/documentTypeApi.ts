import { admissionClient, unwrap } from '@/shared/api/clients'
import type {
  CreateDocumentTypeRequest,
  DocumentTypeDto,
  UpdateDocumentTypeRequest,
} from '../types'

export async function listDocumentTypes(): Promise<DocumentTypeDto[]> {
  return unwrap(admissionClient.GET('/admissions/document-types'))
}

export async function createDocumentType(
  body: CreateDocumentTypeRequest,
): Promise<DocumentTypeDto> {
  return unwrap(admissionClient.POST('/admissions/document-types', { body }))
}

export async function updateDocumentType(
  id: string,
  body: UpdateDocumentTypeRequest,
): Promise<DocumentTypeDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/document-types/{id}', {
      params: { path: { id } },
      body,
    }),
  )
}

export async function deleteDocumentType(id: string): Promise<void> {
  await unwrap(
    admissionClient.DELETE('/admissions/document-types/{id}', {
      params: { path: { id } },
    }),
  )
}

export async function reorderDocumentTypes(
  ids: string[],
): Promise<DocumentTypeDto[]> {
  return unwrap(
    admissionClient.PUT('/admissions/document-types/order', {
      body: { ids },
    }),
  )
}
