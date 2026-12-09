import type { components } from '@mts241alikhlash/correspondence-api'

export type SettingAssetSlot = components['schemas']['SettingAssetSlot']
export type CorrespondenceSetting =
  components['schemas']['CorrespondenceSetting']
export type UpdateSettingPayload = components['schemas']['UpdateSettingInput']
export type CorrespondenceSigner = components['schemas']['CorrespondenceSigner']
export type CreateSignerPayload = components['schemas']['CreateSignerInput']
export type UpdateSignerPayload = components['schemas']['UpdateSignerInput']

export type SettingAssetUrls = Record<SettingAssetSlot, string | null>

export interface SaveSignerResult {
  signer: CorrespondenceSigner
  uploadError: Error | null
}
