import type { components, operations } from '@mts241alikhlash/counseling-api'

export type LetterSettings = components['schemas']['LetterSettingsDto']
export type UpdateLetterSettingsInput =
  components['schemas']['UpdateLetterSettingsInput']
export type LetterAssetKind = components['schemas']['LetterAssetKind']
export type LetterSigner = components['schemas']['LetterSignerDto']
export type CreateSignerInput = components['schemas']['CreateSignerInput']
export type UpdateSignerInput = components['schemas']['UpdateSignerInput']
export type SignerRoleSlot = components['schemas']['SignerRoleSlot']
export type LetterCounter = components['schemas']['LetterCounterDto']
export type UpdateLetterCounterInput =
  components['schemas']['UpdateLetterCounterInput']
export type LetterType = components['schemas']['LetterType']
export type ListSignersQuery =
  operations['handle_list_signers']['parameters']['query']
