import type { components } from '@mts241alikhlash/admission-api'
import type { LandingContent } from '../landing/types'

export type LandingImageDto = components['schemas']['LandingImageDto']

export type LandingJson =
  | string
  | number
  | boolean
  | null
  | undefined
  | LandingJson[]
  | { [key: string]: LandingJson }

export type LandingRecord = Record<string, LandingJson>

export interface LandingDraftOverview {
  sections: LandingContent
  defaults: LandingContent
  hasUnpublishedChanges: boolean
  publishedAt: string | null
}
