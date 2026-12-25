import { presenceClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type { CreateDeviceInput, DeviceWithToken, GateDevice } from '../types'

export const deviceApi = {
  listAll(): Promise<GateDevice[]> {
    return fetchAllPages<GateDevice>((page, limit) =>
      unwrapPage<GateDevice>(
        presenceClient.GET('/presence/devices', {
          params: { query: { page, limit } },
        }),
      ),
    )
  },

  register(body: CreateDeviceInput): Promise<DeviceWithToken> {
    return unwrap(presenceClient.POST('/presence/devices', { body }))
  },

  rotateToken(id: string): Promise<DeviceWithToken> {
    return unwrap(
      presenceClient.POST('/presence/devices/{id}/rotate-token', {
        params: { path: { id } },
      }),
    )
  },
}
