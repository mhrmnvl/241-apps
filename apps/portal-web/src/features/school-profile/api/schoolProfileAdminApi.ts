import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { portalClient, unwrap, unwrapBlob } from '@/shared/api/clients'
import type {
  AdminSchoolProfile,
  PortalFileResponse,
  SchoolProfileEditorial,
  SchoolProfileRevision,
} from '../types'

function revisionParams({
  draftUpdatedAt,
  publishedAt,
}: SchoolProfileRevision) {
  return {
    query: {
      draftUpdatedAt: draftUpdatedAt ?? undefined,
      publishedAt: publishedAt ?? undefined,
    },
  }
}

export const schoolProfileAdminApi = {
  getProfile: (): Promise<AdminSchoolProfile> =>
    unwrap(portalClient.GET('/portal/school-profile')),

  saveDraft: (
    body: SchoolProfileEditorial,
    seen: SchoolProfileRevision,
  ): Promise<AdminSchoolProfile> =>
    unwrap(
      portalClient.PUT('/portal/school-profile/draft', {
        params: revisionParams(seen),
        body,
      }),
    ),

  publish: (seen: SchoolProfileRevision): Promise<AdminSchoolProfile> =>
    unwrap(
      portalClient.POST('/portal/school-profile/publish', {
        params: revisionParams(seen),
      }),
    ),

  discard: (seen: SchoolProfileRevision): Promise<AdminSchoolProfile> =>
    unwrap(
      portalClient.POST('/portal/school-profile/discard', {
        params: revisionParams(seen),
      }),
    ),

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
