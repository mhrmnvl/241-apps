import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { portalClient, unwrap } from '@/shared/api/clients'
import type { FileItem } from '../types'

export const fileApi = {
  list(): Promise<FileItem[]> {
    return unwrap(portalClient.GET('/files'))
  },

  upload(file: File): Promise<FileItem> {
    return unwrap(
      portalClient.POST('/files/upload', {
        params: { query: { appKey: 'ADMIN' } },
        ...uploadFormData(file),
      }),
    )
  },

  remove(id: string): Promise<void> {
    return unwrap<void>(
      portalClient.DELETE('/files/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
