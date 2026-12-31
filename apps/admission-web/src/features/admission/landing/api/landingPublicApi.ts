import { admissionClient, portalClient, unwrap } from '@/shared/api/clients'
import {
  mergeLandingContent,
  parseLandingContent,
  parseLandingPublished,
} from '../schemas/landingSchemas'
import type {
  ActiveDownloadDto,
  ActiveWavesResponseDto,
  CommunityStory,
  LandingContent,
} from '../types'

export async function getPublishedLanding(): Promise<LandingContent> {
  const raw = await unwrap(admissionClient.GET('/admissions/landing'))
  return parseLandingContent(raw)
}

export async function getLandingDraftSections(): Promise<LandingContent> {
  const draft = await unwrap(admissionClient.GET('/admissions/landing/draft'))
  return mergeLandingContent(
    parseLandingPublished(draft.sections),
    parseLandingContent(draft.defaults),
  )
}

export async function getActiveWaves(): Promise<ActiveWavesResponseDto> {
  return unwrap(admissionClient.GET('/admissions/waves/active'))
}

export async function getActiveDownloads(): Promise<ActiveDownloadDto[]> {
  return unwrap(admissionClient.GET('/admissions/downloads/active'))
}

export async function getCommunityStories(): Promise<CommunityStory[]> {
  return unwrap(
    portalClient.GET('/portal/public/stories', {
      params: { query: { page: 1, limit: 12 } },
    }),
  )
}
