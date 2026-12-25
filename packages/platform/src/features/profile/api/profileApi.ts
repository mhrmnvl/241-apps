import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { identityClient } from '../../../clients/identity'
import type { ProfileUpdatePayload } from '../types'

export const profileApi = {
  getProfileByUserId: (userId: string) =>
    unwrap(
      identityClient.GET('/profiles/{userId}', {
        params: { path: { userId } },
      }),
    ),

  getMyProfile: () => unwrap(identityClient.GET('/profiles/me')),

  updateMyProfile: (body: ProfileUpdatePayload) =>
    unwrap(identityClient.PATCH('/profiles/me', { body })),

  updateProfileByUserId: (userId: string, body: ProfileUpdatePayload) =>
    unwrap(
      identityClient.PATCH('/profiles/{userId}', {
        params: { path: { userId } },
        body,
      }),
    ),

  setMyPhoto: (file: File) =>
    unwrap(
      identityClient.POST('/profiles/me/photo', { ...uploadFormData(file) }),
    ),

  clearMyPhoto: () => unwrap(identityClient.DELETE('/profiles/me/photo')),
}
