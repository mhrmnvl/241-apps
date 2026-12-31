import { admissionClient, unwrap } from '@/shared/api/clients'
import {
  mergeLandingContent,
  parseLandingContent,
  parseLandingPublished,
} from '../../landing/schemas/landingSchemas'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import type { LandingImagePurpose } from '../../shared/types'
import type { LandingDraftOverview, LandingImageDto } from '../types'

export async function getLandingDraft(): Promise<LandingDraftOverview> {
  const raw = await unwrap(admissionClient.GET('/admissions/landing/draft'))
  const defaults = parseLandingContent(raw.defaults)
  return {
    sections: mergeLandingContent(
      parseLandingPublished(raw.sections),
      defaults,
    ),
    defaults,
    hasUnpublishedChanges: raw.hasUnpublishedChanges,
    publishedAt: raw.publishedAt ?? null,
  }
}

export async function updateLandingSection<K extends LandingSectionKey>(
  key: K,
  content: LandingContent[K],
): Promise<void> {
  await unwrap(
    admissionClient.PUT('/admissions/landing/sections/{key}', {
      params: { path: { key } },
      body: { content: {} },
      bodySerializer: () => JSON.stringify({ content }),
    }),
  )
}

export async function publishLanding(): Promise<void> {
  await unwrap(admissionClient.POST('/admissions/landing/publish'))
}

export async function discardLandingDraft(): Promise<void> {
  await unwrap(admissionClient.POST('/admissions/landing/discard'))
}

export async function uploadLandingImage(
  file: File,
  purpose: LandingImagePurpose,
): Promise<LandingImageDto> {
  const formData = new FormData()
  formData.append('file', file)
  formData.append('purpose', purpose)
  return unwrap(
    admissionClient.POST('/admissions/landing/images', {
      body: { file: file.name, purpose },
      bodySerializer: () => formData,
    }),
  )
}
