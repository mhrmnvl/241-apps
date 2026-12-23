import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { correspondenceClient, unwrap, unwrapBlob } from '@/shared/api/clients'
import type {
  CreateSignerPayload,
  SettingAssetSlot,
  UpdateSettingPayload,
  UpdateSignerPayload,
} from '../types'

export const settingsApi = {
  getSetting: () =>
    unwrap(correspondenceClient.GET('/correspondence/settings')),

  updateSetting: (body: UpdateSettingPayload) =>
    unwrap(correspondenceClient.PUT('/correspondence/settings', { body })),

  downloadAsset: (slot: SettingAssetSlot) =>
    unwrapBlob(
      correspondenceClient.GET('/correspondence/settings/assets/{slot}', {
        params: { path: { slot } },
        parseAs: 'blob',
      }),
    ),

  uploadAsset: (slot: SettingAssetSlot, file: File) =>
    unwrap(
      correspondenceClient.POST('/correspondence/settings/assets/{slot}', {
        params: { path: { slot } },
        ...uploadFormData(file),
      }),
    ),

  listSigners: (includeInactive = true) =>
    unwrap(
      correspondenceClient.GET('/correspondence/signers', {
        params: { query: { includeInactive } },
      }),
    ),

  createSigner: (body: CreateSignerPayload) =>
    unwrap(correspondenceClient.POST('/correspondence/signers', { body })),

  updateSigner: (id: string, body: UpdateSignerPayload) =>
    unwrap(
      correspondenceClient.PATCH('/correspondence/signers/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteSigner: (id: string) =>
    unwrap<void>(
      correspondenceClient.DELETE('/correspondence/signers/{id}', {
        params: { path: { id } },
      }),
    ),

  downloadSignature: (id: string) =>
    unwrapBlob(
      correspondenceClient.GET('/correspondence/signers/{id}/signature', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),

  uploadSignature: (id: string, file: File) =>
    unwrap(
      correspondenceClient.POST('/correspondence/signers/{id}/signature', {
        params: { path: { id } },
        ...uploadFormData(file),
      }),
    ),
}
