import { admissionClient, unwrap } from '@/shared/api/clients'
import { parseLandingPublished } from '../schemas/landingSchemas'
import type {
  ActiveDownloadDto,
  ActiveWavesResponseDto,
  LandingPublished,
} from '../types'

export async function getPublishedLanding(): Promise<LandingPublished> {
  const raw = await unwrap(admissionClient.GET('/admissions/landing'))
  return parseLandingPublished(raw)
}

export async function getLandingDraftSections(): Promise<LandingPublished> {
  const draft = await unwrap(admissionClient.GET('/admissions/landing/draft'))
  return parseLandingPublished(draft.sections)
}

export async function getActiveWaves(): Promise<ActiveWavesResponseDto> {
  return unwrap(admissionClient.GET('/admissions/waves/active'))
}

export async function getActiveDownloads(): Promise<ActiveDownloadDto[]> {
  return unwrap(admissionClient.GET('/admissions/downloads/active'))
}
