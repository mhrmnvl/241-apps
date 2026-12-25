import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { identityClient } from '../../../clients/identity'
import type { AddressSavePayload } from '../types'

export const addressApi = {
  getProvinces: () => unwrap(identityClient.GET('/regions/provinces')),

  getRegionChildren: (code: string) =>
    unwrap(
      identityClient.GET('/regions/{code}/children', {
        params: { path: { code } },
      }),
    ),

  getMyAddresses: () => unwrap(identityClient.GET('/profiles/me/addresses')),

  getAddressesByUserId: (userId: string) =>
    unwrap(
      identityClient.GET('/profiles/{userId}/addresses', {
        params: { path: { userId } },
      }),
    ),

  createMyAddress: (body: AddressSavePayload) =>
    unwrap(identityClient.POST('/profiles/me/addresses', { body })),

  createAddressForUser: (userId: string, body: AddressSavePayload) =>
    unwrap(
      identityClient.POST('/profiles/{userId}/addresses', {
        params: { path: { userId } },
        body,
      }),
    ),

  updateMyAddress: (addressId: string, body: AddressSavePayload) =>
    unwrap(
      identityClient.PATCH('/profiles/me/addresses/{addressId}', {
        params: { path: { addressId } },
        body,
      }),
    ),

  updateAddressForUser: (
    userId: string,
    addressId: string,
    body: AddressSavePayload,
  ) =>
    unwrap(
      identityClient.PATCH('/profiles/{userId}/addresses/{addressId}', {
        params: { path: { userId, addressId } },
        body,
      }),
    ),
}
