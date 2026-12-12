import { admissionClient, unwrap } from '@/shared/api/clients'
import type {
  MyApplicationDto,
  PublicRegisterApplicantRequest,
  RegisteredApplicantDto,
} from '../../shared/types'

export async function registerApplicant(
  body: PublicRegisterApplicantRequest,
): Promise<RegisteredApplicantDto> {
  return unwrap(admissionClient.POST('/admissions/register', { body }))
}

export async function ensureMyApplication(): Promise<MyApplicationDto> {
  return unwrap(admissionClient.POST('/admissions/my-application/ensure'))
}
