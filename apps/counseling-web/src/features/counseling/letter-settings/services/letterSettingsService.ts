import { letterSettingsApi } from '../api/letterSettingsApi'
import type {
  CreateSignerInput,
  LetterAssetKind,
  ListSignersQuery,
  UpdateLetterCounterInput,
  UpdateLetterSettingsInput,
  UpdateSignerInput,
} from '../types'

export const letterSettingsService = {
  getSettings: () => letterSettingsApi.getSettings(),
  updateSettings: (body: UpdateLetterSettingsInput) =>
    letterSettingsApi.updateSettings(body),
  uploadAsset: (kind: LetterAssetKind, file: File) =>
    letterSettingsApi.uploadAsset(kind, file),
  getCounters: (year?: number) => letterSettingsApi.getCounters(year),
  updateCounter: (body: UpdateLetterCounterInput) =>
    letterSettingsApi.updateCounter(body),
  listSigners: (query?: ListSignersQuery) =>
    letterSettingsApi.listSigners(query),
  createSigner: (body: CreateSignerInput) =>
    letterSettingsApi.createSigner(body),
  updateSigner: (id: string, body: UpdateSignerInput) =>
    letterSettingsApi.updateSigner(id, body),
  deleteSigner: (id: string) => letterSettingsApi.deleteSigner(id),
  uploadSignerSignature: (id: string, file: File) =>
    letterSettingsApi.uploadSignerSignature(id, file),
}
