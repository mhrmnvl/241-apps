import type { Schemas } from '../../../clients/identity'

export type LoginPayload = Schemas['LoginDto']
export type ChangePasswordPayload = Schemas['ChangePasswordDto']
export type ResetPasswordPayload = Schemas['ResetPasswordDto']
export type SsoExchangePayload = Schemas['SsoExchangeDto']
export type SsoApp = Schemas['SsoAppResponseDto']
export type AuthUser = Schemas['AuthMeResponseDto'] &
  Pick<Schemas['ProfileWithAvatarResponseDto'], 'avatarUrl'>
