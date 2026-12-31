import { z } from 'zod'
import type {
  LandingClosingContent,
  LandingContent,
  LandingFaqContent,
  LandingHeroContent,
  LandingInfoContent,
  LandingLifeContent,
  LandingPublished,
  LandingStoriesContent,
  LandingStepsContent,
} from '../types'

const imageRefSchema = z.union([
  z.object({ imageId: z.string().min(1) }),
  z.object({ src: z.string().min(1) }),
])

export const landingHeroSchema: z.ZodType<LandingHeroContent> = z.object({
  eyebrow: z.string(),
  titleLines: z.array(z.string()),
  description: z.string(),
  registerLabel: z.string(),
  guideLabel: z.string(),
  exploreLabel: z.string(),
  photoNoteLines: z.array(z.string()),
  schoolPhoto: z.object({
    image: imageRefSchema,
    alt: z.string(),
    caption: z.string(),
  }),
  studyPhoto: z.object({
    image: imageRefSchema,
    alt: z.string(),
    title: z.string(),
    tag: z.string(),
  }),
})

export const landingLifeSchema: z.ZodType<LandingLifeContent> = z.object({
  label: z.string(),
  titleLines: z.array(z.string()),
  description: z.string(),
  footnote: z.string(),
  linkLabel: z.string(),
  photos: z.array(
    z.object({
      image: imageRefSchema,
      alt: z.string(),
      title: z.string(),
      caption: z.string(),
    }),
  ),
})

export const landingInfoSchema: z.ZodType<LandingInfoContent> = z.object({
  title: z.string(),
  description: z.string(),
  posters: z.array(
    z.object({
      image: imageRefSchema,
      alt: z.string(),
      caption: z.string().nullable(),
    }),
  ),
})

export const landingStepsSchema: z.ZodType<LandingStepsContent> = z.object({
  title: z.string(),
  description: z.string(),
  items: z.array(z.object({ title: z.string(), description: z.string() })),
})

export const landingFaqSchema: z.ZodType<LandingFaqContent> = z.object({
  title: z.string(),
  description: z.string(),
  items: z.array(z.object({ question: z.string(), answer: z.string() })),
})

export const landingStoriesSchema: z.ZodType<LandingStoriesContent> = z.object({
  label: z.string(),
  title: z.string(),
  description: z.string(),
  items: z.array(
    z.object({
      kind: z.string(),
      quote: z.string(),
      name: z.string(),
      position: z.string().nullable(),
      tags: z.array(z.string()),
      photo: imageRefSchema.nullable(),
      placeholder: z.boolean().optional(),
    }),
  ),
})

export const landingClosingSchema: z.ZodType<LandingClosingContent> = z.object({
  title: z.string(),
  description: z.string(),
  registerLabel: z.string(),
  requirementsLabel: z.string(),
  photo: z.object({
    image: imageRefSchema,
    alt: z.string(),
  }),
})

function isPlainRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

export function parseSection<T>(schema: z.ZodType<T>, raw: unknown): T | null {
  if (raw === null || raw === undefined) return null
  const result = schema.safeParse(raw)
  return result.success ? result.data : null
}

export function parseLandingPublished(raw: unknown): LandingPublished {
  const source = isPlainRecord(raw) ? raw : {}
  return {
    hero: parseSection(landingHeroSchema, source.hero),
    life: parseSection(landingLifeSchema, source.life),
    info: parseSection(landingInfoSchema, source.info),
    steps: parseSection(landingStepsSchema, source.steps),
    faq: parseSection(landingFaqSchema, source.faq),
    stories: parseSection(landingStoriesSchema, source.stories),
    closing: parseSection(landingClosingSchema, source.closing),
  }
}

const landingContentSchema: z.ZodType<LandingContent> = z.object({
  hero: landingHeroSchema,
  life: landingLifeSchema,
  info: landingInfoSchema,
  steps: landingStepsSchema,
  faq: landingFaqSchema,
  stories: landingStoriesSchema,
  closing: landingClosingSchema,
})

export function parseLandingContent(raw: unknown): LandingContent {
  return landingContentSchema.parse(raw)
}

export function mergeLandingContent(
  sections: LandingPublished,
  defaults: LandingContent,
): LandingContent {
  return {
    hero: sections.hero ?? defaults.hero,
    life: sections.life ?? defaults.life,
    info: sections.info ?? defaults.info,
    steps: sections.steps ?? defaults.steps,
    faq: sections.faq ?? defaults.faq,
    stories: sections.stories ?? defaults.stories,
    closing: sections.closing ?? defaults.closing,
  }
}
