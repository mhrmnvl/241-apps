import { identityClient, unwrap } from '@/shared/api/clients'
import type {
  CreateAddressPayload,
  CreateSchoolUnitPayload,
  ReplaceSocialMediasPayload,
  SchoolUnitAddressRecord,
  SchoolUnitDetail,
  SocialMediaChoice,
  UpdateAddressPayload,
  UpdateSchoolUnitPayload,
} from '../types'

export const schoolUnitApi = {
  getSchoolUnit: () =>
    unwrap<SchoolUnitDetail>(identityClient.GET('/school-units')),

  createSchoolUnit: (body: CreateSchoolUnitPayload) =>
    unwrap<SchoolUnitDetail>(identityClient.POST('/school-units', { body })),

  updateSchoolUnit: (body: UpdateSchoolUnitPayload) =>
    unwrap<SchoolUnitDetail>(identityClient.PATCH('/school-units', { body })),

  getSchoolUnitAddress: () =>
    unwrap<SchoolUnitAddressRecord | null>(
      identityClient.GET('/school-unit-addresses'),
    ),

  createSchoolUnitAddress: (body: CreateAddressPayload) =>
    unwrap<SchoolUnitAddressRecord>(
      identityClient.POST('/school-unit-addresses', { body }),
    ),

  updateSchoolUnitAddress: (body: UpdateAddressPayload) =>
    unwrap<SchoolUnitAddressRecord>(
      identityClient.PATCH('/school-unit-addresses', { body }),
    ),

  getSocialMedias: () =>
    unwrap<SocialMediaChoice[]>(
      identityClient.GET('/school-unit-social-medias'),
    ),

  replaceSocialMedias: (body: ReplaceSocialMediasPayload) =>
    unwrap<SocialMediaChoice[]>(
      identityClient.PUT('/school-unit-social-medias', { body }),
    ),
}
