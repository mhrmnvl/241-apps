import type { SchoolProfileEditorial, SchoolProfileFormValues } from '../types'
import { toDraftLists, toFormLists } from './profileListMappers'
import { toDraftParts, toFormParts } from './sitePartMappers'

export function toFormValues(
  editorial: SchoolProfileEditorial,
): SchoolProfileFormValues {
  return {
    hero: {
      headline: editorial.hero.headline,
      description: editorial.hero.description,
      primaryCtaLabel: editorial.hero.primaryCtaLabel,
      primaryCtaUrl: editorial.hero.primaryCtaUrl,
      slides: editorial.hero.slides.map((slide) => ({
        fileId: slide.fileId ?? null,
        builtInSrc: slide.builtInSrc ?? null,
        title: slide.title,
        caption: slide.caption ?? '',
        alt: slide.alt,
      })),
    },
    about: {
      principalGreetingTitle: editorial.about.principalGreetingTitle ?? '',
      principalGreetingBody: editorial.about.principalGreetingBody ?? '',
      principalPhotoFileId: editorial.about.principalPhotoFileId ?? null,
      history: editorial.about.history ?? '',
      vision: editorial.about.vision ?? '',
      missions: [...(editorial.about.missions ?? [])],
      accreditation: {
        grade: editorial.about.accreditation?.grade ?? '',
        certificateNumber:
          editorial.about.accreditation?.certificateNumber ?? '',
        year:
          editorial.about.accreditation?.year !== null &&
          editorial.about.accreditation?.year !== undefined
            ? String(editorial.about.accreditation.year)
            : '',
      },
      serviceHours: editorial.about.serviceHours ?? '',
    },
    highlights: (editorial.highlights ?? []).map((item) => ({
      title: item.title,
      description: item.description,
    })),
    gravityPills: [...(editorial.gravityPills ?? [])],
    ...toFormLists(editorial),
    ...toFormParts(editorial),
  }
}

function nullableTrimmed(value: string): string | null {
  const trimmed = value.trim()
  return trimmed.length > 0 ? trimmed : null
}

export function toDraftPayload(
  values: SchoolProfileFormValues,
): SchoolProfileEditorial {
  const grade = values.about.accreditation.grade.trim()
  const certificateNumber = nullableTrimmed(
    values.about.accreditation.certificateNumber,
  )
  const yearRaw = values.about.accreditation.year.trim()
  const year = yearRaw.length > 0 ? Number(yearRaw) : null

  return {
    hero: {
      headline: values.hero.headline.trim(),
      description: values.hero.description.trim(),
      primaryCtaLabel: values.hero.primaryCtaLabel.trim(),
      primaryCtaUrl: values.hero.primaryCtaUrl.trim(),
      slides: values.hero.slides.map((slide) => ({
        fileId: slide.fileId ?? null,
        builtInSrc: slide.builtInSrc ?? null,
        title: slide.title.trim(),
        caption: slide.caption.trim(),
        alt: slide.alt.trim(),
      })),
    },
    about: {
      principalGreetingTitle: nullableTrimmed(
        values.about.principalGreetingTitle,
      ),
      principalGreetingBody: nullableTrimmed(
        values.about.principalGreetingBody,
      ),
      principalPhotoFileId: values.about.principalPhotoFileId ?? null,
      history: nullableTrimmed(values.about.history),
      vision: nullableTrimmed(values.about.vision),
      missions: values.about.missions
        .map((item) => item.trim())
        .filter((item) => item.length > 0),
      accreditation:
        grade.length > 0
          ? {
              grade,
              certificateNumber,
              year,
            }
          : null,
      serviceHours: nullableTrimmed(values.about.serviceHours),
    },
    highlights: values.highlights.map((item) => ({
      title: item.title.trim(),
      description: item.description.trim(),
    })),
    gravityPills: values.gravityPills
      .map((item) => item.trim())
      .filter((item) => item.length > 0),
    ...toDraftLists(values),
    ...toDraftParts(values),
  }
}
