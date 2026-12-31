import { readFileSync } from 'node:fs'
import { parseLandingContent } from '@/features/admission/landing/schemas/landingSchemas'

export const LANDING_DEFAULTS = parseLandingContent(
  JSON.parse(
    readFileSync(
      '../../services/admission-service/src/modules/landing/defaults.json',
      'utf8',
    ),
  ),
)
