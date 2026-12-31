import type { components } from '@mts241alikhlash/assessment-api'

export type SubjectPlacement = components['schemas']['SubjectPlacementDto']

export interface ArrangeableSubject {
  subjectId: string
  name: string
}

export interface ArrangedEntry<T> {
  number: number
  parentLabel: string | null
  letter: string | null
  subject: T
}

export class SubjectOrderMissingError extends Error {
  readonly code = 'SUBJECT_ORDER_UNAVAILABLE'
}

export function arrangeSubjects<T extends ArrangeableSubject>(
  subjects: T[],
  placements: SubjectPlacement[] | undefined,
): ArrangedEntry<T>[] {
  const places = new Map(placements?.map((place) => [place.subjectId, place]))
  const sorted = subjects
    .map((subject) => {
      const place = places.get(subject.subjectId)
      if (!place) throw new SubjectOrderMissingError()
      const { parentLabel = null, sortOrder } = place
      return { parentLabel, sortOrder, subject }
    })
    .sort(
      (a, b) =>
        a.sortOrder - b.sortOrder ||
        a.subject.name.localeCompare(b.subject.name, 'id'),
    )

  const blocks = new Map<string, typeof sorted>()
  for (const item of sorted) {
    const key = item.parentLabel ?? `subject:${item.subject.subjectId}`
    blocks.set(key, [...(blocks.get(key) ?? []), item])
  }

  return [...blocks.values()].flatMap((block, position) =>
    block.map((item, index) => ({
      number: position + 1,
      parentLabel: item.parentLabel,
      letter:
        item.parentLabel === null ? null : String.fromCharCode(97 + index),
      subject: item.subject,
    })),
  )
}
