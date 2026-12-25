import { counselingClient, unwrap } from '@/shared/api/clients'
import type {
  CreateSignerInput,
  LetterAssetKind,
  ListSignersQuery,
  UpdateLetterCounterInput,
  UpdateLetterSettingsInput,
  UpdateSignerInput,
} from '../types'

export const letterSettingsApi = {
  getSettings: () =>
    unwrap(counselingClient.GET('/counseling-letter-settings')),

  updateSettings: (body: UpdateLetterSettingsInput) =>
    unwrap(
      counselingClient.PUT('/counseling-letter-settings', {
        body,
      }),
    ),

  uploadAsset: (kind: LetterAssetKind, file: File) => {
    const form = new FormData()
    form.append('file', file)
    return unwrap(
      counselingClient.POST('/counseling-letter-settings/assets/{kind}', {
        params: { path: { kind } },
        body: { file: file.name },
        bodySerializer: () => form,
      }),
    )
  },

  getCounters: (year?: number) =>
    unwrap(
      counselingClient.GET('/counseling-letter-settings/counters', {
        params: { query: year !== undefined ? { year } : undefined },
      }),
    ),

  updateCounter: (body: UpdateLetterCounterInput) =>
    unwrap(
      counselingClient.PUT('/counseling-letter-settings/counters', {
        body,
      }),
    ),

  listSigners: (query?: ListSignersQuery) =>
    unwrap(
      counselingClient.GET('/counseling-signers', {
        params: { query },
      }),
    ),

  createSigner: (body: CreateSignerInput) =>
    unwrap(
      counselingClient.POST('/counseling-signers', {
        body,
      }),
    ),

  updateSigner: (id: string, body: UpdateSignerInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-signers/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteSigner: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-signers/{id}', {
        params: { path: { id } },
      }),
    ),

  uploadSignerSignature: (id: string, file: File) => {
    const form = new FormData()
    form.append('file', file)
    return unwrap(
      counselingClient.POST('/counseling-signers/{id}/signature', {
        params: { path: { id } },
        body: { file: file.name },
        bodySerializer: () => form,
      }),
    )
  },
}
