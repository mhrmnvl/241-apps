import { settingsApi } from '../api/settingsApi'
import type {
  CorrespondenceSetting,
  CorrespondenceSigner,
  CreateSignerPayload,
  SettingAssetSlot,
  UpdateSettingPayload,
  UpdateSignerPayload,
} from '../types'

export type {
  CorrespondenceSetting,
  CorrespondenceSigner,
  CreateSignerPayload,
  SettingAssetSlot,
  UpdateSettingPayload,
  UpdateSignerPayload,
}

export const settingsService = {
  getSetting: (): Promise<CorrespondenceSetting> => settingsApi.getSetting(),

  updateSetting: (
    payload: UpdateSettingPayload,
  ): Promise<CorrespondenceSetting> => settingsApi.updateSetting(payload),

  uploadAsset: (
    slot: SettingAssetSlot,
    file: File,
  ): Promise<CorrespondenceSetting> => settingsApi.uploadAsset(slot, file),

  downloadAssetOrNull: async (
    slot: SettingAssetSlot,
    hasAssetKey: boolean,
  ): Promise<Blob | null> => {
    if (!hasAssetKey) return null
    try {
      return await settingsApi.downloadAsset(slot)
    } catch {
      return null
    }
  },

  listSigners: (includeInactive = true): Promise<CorrespondenceSigner[]> =>
    settingsApi.listSigners(includeInactive),

  createSigner: (payload: CreateSignerPayload): Promise<CorrespondenceSigner> =>
    settingsApi.createSigner(payload),

  updateSigner: (
    id: string,
    payload: UpdateSignerPayload,
  ): Promise<CorrespondenceSigner> => settingsApi.updateSigner(id, payload),

  deleteSigner: (id: string): Promise<void> => settingsApi.deleteSigner(id),

  uploadSignerSignature: (
    id: string,
    file: File,
  ): Promise<CorrespondenceSigner> => settingsApi.uploadSignature(id, file),

  downloadSignatureOrNull: async (
    id: string,
    hasSignatureKey: boolean,
  ): Promise<Blob | null> => {
    if (!hasSignatureKey) return null
    try {
      return await settingsApi.downloadSignature(id)
    } catch {
      return null
    }
  },
}
