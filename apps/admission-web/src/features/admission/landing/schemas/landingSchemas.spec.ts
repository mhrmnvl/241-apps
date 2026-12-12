import { describe, expect, it } from 'vitest'
import { LANDING_DEFAULTS } from '../data/landingDefaults'
import { mergeLandingContent, parseLandingPublished } from './landingSchemas'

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

  it('merges parsed overrides over LANDING_DEFAULTS without mutating defaults', () => {
    const merged = mergeLandingContent({
      hero: { ...LANDING_DEFAULTS.hero, registerLabel: 'Daftar Cepat' },
      life: null,
      info: null,
      steps: null,
      faq: null,
      stories: null,
      closing: null,
    })

    expect(merged.hero.registerLabel).toBe('Daftar Cepat')
    expect(merged.faq.items.length).toBe(LANDING_DEFAULTS.faq.items.length)
    expect(LANDING_DEFAULTS.hero.registerLabel).toBe('Mulai pendaftaran')
  })

  it('returns LANDING_DEFAULTS when input is null or undefined', () => {
    expect(mergeLandingContent(null)).toEqual(LANDING_DEFAULTS)
    expect(mergeLandingContent(undefined)).toEqual(LANDING_DEFAULTS)
  })
})
