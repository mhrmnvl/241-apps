import { describe, expect, it } from 'vitest'
import { LANDING_DEFAULTS } from '@/test/landingDefaults'
import {
  mergeLandingContent,
  parseLandingContent,
  parseLandingPublished,
} from './landingSchemas'

describe('landingSchemas', () => {
  it('parses valid dynamic sections and falls back on null or malformed payloads', () => {
    const raw: Record<string, unknown> = {
      hero: {
        ...LANDING_DEFAULTS.hero,
        eyebrow: 'PPDB 2026 Custom',
      },
      life: null,
      info: { broken: true },
      steps: {
        title: 'Langkah Custom',
        description: 'Ringkas',
        items: [{ title: 'Langkah 1', description: 'Daftar' }],
      },
      faq: undefined,
      stories: 'invalid-string',
      closing: LANDING_DEFAULTS.closing,
    }

    const parsed = parseLandingPublished(raw)
    expect(parsed.hero?.eyebrow).toBe('PPDB 2026 Custom')
    expect(parsed.life).toBeNull()
    expect(parsed.info).toBeNull()
    expect(parsed.steps?.title).toBe('Langkah Custom')
    expect(parsed.faq).toBeNull()
    expect(parsed.stories).toBeNull()
    expect(parsed.closing?.title).toBe(LANDING_DEFAULTS.closing.title)
  })

  it('fills the sections that nobody has changed with the defaults', () => {
    const changed = { ...LANDING_DEFAULTS.hero, registerLabel: 'Daftar Cepat' }
    const merged = mergeLandingContent(
      parseLandingPublished({ hero: changed }),
      LANDING_DEFAULTS,
    )
    expect(merged).toEqual({ ...LANDING_DEFAULTS, hero: changed })
  })

  it('refuses an answer in which a section is missing', () => {
    const { faq, ...rest } = LANDING_DEFAULTS
    expect(parseLandingContent({ ...rest, faq })).toEqual(LANDING_DEFAULTS)
    expect(() => parseLandingContent(rest)).toThrow()
  })
})
