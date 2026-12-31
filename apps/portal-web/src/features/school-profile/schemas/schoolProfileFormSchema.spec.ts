import { describe, expect, it } from 'vitest'
import { tabForErrorPath } from '../utils/profileParts'
import type { SchoolProfileEditorial } from '@/features/landing'
import {
  isSafeCtaUrl,
  schoolProfileFormSchema,
} from './schoolProfileFormSchema'
import { toDraftPayload, toFormValues } from './schoolProfileMappers'

function makeEditorial(
  overrides: Partial<SchoolProfileEditorial> = {},
): SchoolProfileEditorial {
  return {
    hero: {
      headline: 'Judul Utama',
      description: 'Deskripsi hero madrasah.',
      primaryCtaLabel: 'Daftar PPDB',
      primaryCtaUrl: 'https://admission.mts241alikhlash.sch.id',
      slides: [
        {
          fileId: null,
          builtInSrc: '/hero/baiat.webp',
          title: 'Baiat Siswa',
          caption: 'Kegiatan siswa.',
          alt: 'Siswa mengikuti baiat',
        },
      ],
    },
    about: {
      principalGreetingTitle: 'Sambutan',
      principalGreetingBody: 'Assalamualaikum.',
      principalPhotoFileId: null,
      history: 'Sejarah singkat.',
      vision: 'Unggul berakhlak.',
      missions: ['Membina akhlak'],
      accreditation: {
        grade: 'A',
        certificateNumber: 'SK-01',
        year: 2024,
      },
      serviceHours: '07.00 - 15.00 WIB',
    },
    highlights: [{ title: 'Tahfidz', description: 'Program tahfidz rutin.' }],
    gravityPills: ['Kurikulum Merdeka'],
    ...overrides,
  }
}

describe('schoolProfileFormSchema and mappers', () => {
  it('validates CTA URL safety strictly', () => {
    expect(isSafeCtaUrl('/ppdb')).toBe(true)
    expect(isSafeCtaUrl('https://admission.mts241alikhlash.sch.id')).toBe(true)
    expect(isSafeCtaUrl('//evil.example/phish')).toBe(false)
    expect(isSafeCtaUrl('javascript:alert(1)')).toBe(false)
    expect(isSafeCtaUrl('https://example.com/\nheader')).toBe(false)
  })

  it('maps validation error paths to the corresponding settings tab', () => {
    expect(tabForErrorPath('hero.slides[0].title')).toBe('hero')
    expect(tabForErrorPath('about.vision')).toBe('vision')
    expect(tabForErrorPath('about.missions[0]')).toBe('vision')
    expect(tabForErrorPath('about.accreditation.year')).toBe('accreditation')
    expect(tabForErrorPath('highlights[0].title')).toBe('accreditation')
    expect(tabForErrorPath('gravityPills[0]')).toBe('accreditation')
    expect(tabForErrorPath('about.history')).toBe('about')
    expect(tabForErrorPath('structure.needs[0].roleId')).toBe('structure')
    expect(tabForErrorPath('downloads[0].fileId')).toBe('downloads')
    expect(tabForErrorPath('about.principalGreetingBody')).toBe('about')
    expect(tabForErrorPath('dayActivities[1].startTime')).toBe('dayActivities')
    expect(tabForErrorPath('letters[0].needs')).toBe('letters')
  })

  it('enforces array limits and accreditation year bounds', () => {
    const validValues = toFormValues(makeEditorial())
    expect(schoolProfileFormSchema.safeParse(validValues).success).toBe(true)

    const tooManySlides = {
      ...validValues,
      hero: {
        ...validValues.hero,
        slides: Array.from({ length: 11 }, () => ({
          ...validValues.hero.slides[0],
        })),
      },
    }
    expect(schoolProfileFormSchema.safeParse(tooManySlides).success).toBe(false)

    const tooManyMissions = {
      ...validValues,
      about: {
        ...validValues.about,
        missions: Array.from({ length: 21 }, (_, idx) => `Misi ${idx}`),
      },
    }
    expect(schoolProfileFormSchema.safeParse(tooManyMissions).success).toBe(
      false,
    )

    const tooManyHighlights = {
      ...validValues,
      highlights: Array.from({ length: 9 }, (_, idx) => ({
        title: `P${idx}`,
        description: 'Desc',
      })),
    }
    expect(schoolProfileFormSchema.safeParse(tooManyHighlights).success).toBe(
      false,
    )

    const tooManyPills = {
      ...validValues,
      gravityPills: Array.from({ length: 17 }, (_, idx) => `Pill ${idx}`),
    }
    expect(schoolProfileFormSchema.safeParse(tooManyPills).success).toBe(false)

    const badYearLow = {
      ...validValues,
      about: {
        ...validValues.about,
        accreditation: { grade: 'A', certificateNumber: '', year: '1949' },
      },
    }
    expect(schoolProfileFormSchema.safeParse(badYearLow).success).toBe(false)

    const badYearHigh = {
      ...validValues,
      about: {
        ...validValues.about,
        accreditation: { grade: 'A', certificateNumber: '', year: '2101' },
      },
    }
    expect(schoolProfileFormSchema.safeParse(badYearHigh).success).toBe(false)

    const missingGrade = {
      ...validValues,
      about: {
        ...validValues.about,
        accreditation: { grade: '', certificateNumber: 'SK-1', year: '2024' },
      },
    }
    expect(schoolProfileFormSchema.safeParse(missingGrade).success).toBe(false)
  })

  it('defaults omitted optional arrays in toFormValues and normalizes toDraftPayload', () => {
    const minimal: SchoolProfileEditorial = {
      hero: {
        headline: '  Judul  ',
        description: '  Desc  ',
        primaryCtaLabel: '  Daftar  ',
        primaryCtaUrl: '  /ppdb  ',
        slides: [
          { title: 'Slide 1', alt: 'Alt 1', builtInSrc: '/hero/baiat.webp' },
        ],
      },
      about: {
        vision: '   ',
      },
    }

    const formValues = toFormValues(minimal)
    expect(formValues.about.missions).toEqual([])
    expect(formValues.highlights).toEqual([])
    expect(formValues.gravityPills).toEqual([])
    expect(formValues.structure).toEqual({ roles: [], needs: [] })
    expect(formValues.downloads).toEqual([])
    expect(formValues.organizations).toEqual([])
    expect(formValues.milestones).toEqual([])
    expect(formValues.dayActivities).toEqual([])
    expect(formValues.letters).toEqual([])
    expect(formValues.hero.slides[0].caption).toBe('')
    expect(formValues.hero.slides[0].fileId).toBeNull()

    const payload = toDraftPayload(formValues)
    expect(payload.hero.headline).toBe('Judul')
    expect(payload.about.vision).toBeNull()
    expect(payload.about.accreditation).toBeNull()
  })
})
