import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { portalClient, unwrap } from '@/shared/api/clients'
import type { MediaLibraryItem, UploadedPortalFile } from '../types'

export const mediaApi = {
  listLibrary(): Promise<MediaLibraryItem[]> {
    return unwrap(portalClient.GET('/portal/media'))
  },

  upload(file: File): Promise<UploadedPortalFile> {
    const form = uploadFormData(file)
    return unwrap(
      portalClient.POST('/files/upload', {
        params: { query: { appKey: 'PORTAL' } },
        body: form.body,
        bodySerializer: form.bodySerializer,
      }),
    )
  },
}
