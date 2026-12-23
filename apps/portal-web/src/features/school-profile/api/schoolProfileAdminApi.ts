import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { portalClient, unwrap, unwrapBlob } from '@/shared/api/clients'
import type {
  AdminSchoolProfile,
  PortalFileResponse,
  SchoolProfileEditorial,
} from '../types'

export const schoolProfileAdminApi = {
  getProfile: (): Promise<AdminSchoolProfile> =>
    unwrap(portalClient.GET('/portal/school-profile')),

  saveDraft: (body: SchoolProfileEditorial): Promise<AdminSchoolProfile> =>
    unwrap(portalClient.PUT('/portal/school-profile/draft', { body })),

  publish: (): Promise<AdminSchoolProfile> =>
    unwrap(portalClient.POST('/portal/school-profile/publish')),

  discard: (): Promise<AdminSchoolProfile> =>
    unwrap(portalClient.POST('/portal/school-profile/discard')),

  uploadImage: (file: File): Promise<PortalFileResponse> =>
    unwrap(
      portalClient.POST('/portal/school-profile/images', uploadFormData(file)),
    ),

  fetchMediaBlob: (fileId: string): Promise<Blob> =>
    unwrapBlob(
      portalClient.GET('/portal/school-profile/media/{fileId}', {
        params: { path: { fileId } },
        parseAs: 'blob',
      }),
    ),
}
