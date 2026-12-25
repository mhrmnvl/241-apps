import type { Schemas } from '../../../clients/identity'
import type { AddressRecord } from '../../address'

export type ProfileRecord = Schemas['ProfileWithAvatarResponseDto']
export type ProfileUpdatePayload = Schemas['UpdateProfileDto']

export interface SchoolIdentity {
  employmentStatus?: string | null
  primaryPosition?: string | null
  additionalDuties?: string | null
  positionCategory?: string | null
  hireDate?: string | null
  taughtSubjects?: string | null
  className?: string | null
  gradeLevel?: string | null
  supervisorName?: string | null
}

export type SchoolIdentityProvider = (context: {
  isOwnProfile: boolean
}) => Promise<SchoolIdentity | null>

export interface ProfileDetail extends ProfileRecord {
  address: AddressRecord | null
  schoolIdentity: SchoolIdentity | null
}
