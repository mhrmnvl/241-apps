import { admissionClient, unwrap } from '@/shared/api/clients'
import type { DownloadAdminDto, DownloadSavePayload } from '../types'

export function buildDownloadFormData(payload: DownloadSavePayload): FormData {
  const formData = new FormData()
  formData.append('title', payload.title.trim())
  formData.append('description', payload.description.trim())
  formData.append('isActive', String(payload.isActive))
  if (payload.file) formData.append('file', payload.file)
  return formData
}

export async function listDownloads(): Promise<DownloadAdminDto[]> {
  return unwrap(admissionClient.GET('/admissions/downloads'))
}

export async function createDownload(
  payload: DownloadSavePayload,
): Promise<DownloadAdminDto> {
  const formData = buildDownloadFormData(payload)
  return unwrap(
    admissionClient.POST('/admissions/downloads', {
      body: {
        title: payload.title.trim(),
        description: payload.description.trim(),
        isActive: payload.isActive,
        file: payload.file?.name ?? null,
      },
      bodySerializer: () => formData,
    }),
  )
}

export async function updateDownload(
  id: string,
  payload: DownloadSavePayload,
): Promise<DownloadAdminDto> {
  const formData = buildDownloadFormData(payload)
  return unwrap(
    admissionClient.PATCH('/admissions/downloads/{id}', {
      params: { path: { id } },
      body: {
        title: payload.title.trim(),
        description: payload.description.trim(),
        isActive: payload.isActive,
        file: payload.file?.name ?? null,
      },
      bodySerializer: () => formData,
    }),
  )
}

export async function deleteDownload(id: string): Promise<void> {
  await unwrap(
    admissionClient.DELETE('/admissions/downloads/{id}', {
      params: { path: { id } },
    }),
  )
}

export async function reorderDownloads(
  ids: string[],
): Promise<DownloadAdminDto[]> {
  return unwrap(
    admissionClient.PUT('/admissions/downloads/order', {
      body: { ids },
    }),
  )
}
