import type { Schemas } from '../../../clients/identity'

export type LoginPayload = Schemas['LoginDto']
export type ChangePasswordPayload = Schemas['ChangePasswordDto']
export type ResetPasswordPayload = Schemas['ResetPasswordDto']
export type SsoExchangePayload = Schemas['SsoExchangeDto']
export type SsoApp = Schemas['SsoAppResponseDto']
type SignedInUser = Schemas['AuthMeResponseDto']
export type AuthUser = Omit<SignedInUser, 'roleNames'> &
  Partial<Pick<SignedInUser, 'roleNames'>> &
  Pick<Schemas['ProfileWithAvatarResponseDto'], 'avatarUrl'>
