import type { LocalSearchHit, PublicSchoolProfile } from '../types'
import { subjectGroupLabel } from './subjectGroupLabel'

export function searchLocalProfile(
  profile: PublicSchoolProfile | null | undefined,
  rawQuery: string,
): LocalSearchHit[] {
  const needle = rawQuery.trim().toLowerCase()
  if (!needle || !profile) return []

  const hits: LocalSearchHit[] = []
  const seen = new Set<string>()
  const pushHit = (hit: LocalSearchHit) => {
    if (seen.has(hit.id)) return
    seen.add(hit.id)
    hits.push(hit)
  }

  for (const grade of profile.academic?.grades ?? []) {
    for (const group of grade.subjectGroups) {
      const groupLabel = subjectGroupLabel(group)
      for (const subject of group.subjects) {
        const haystack =
          `${subject.name} ${subject.code ?? ''} ${grade.name} ${groupLabel}`.toLowerCase()
        if (haystack.includes(needle)) {
          pushHit({
            id: `subj-${grade.id}-${subject.code ?? subject.name}`,
            title: subject.code
              ? `${subject.code} ${subject.name}`
              : subject.name,
            category: `${grade.name} · ${groupLabel}`,
            to: '/#kurikulum',
          })
        }
      }
    }
  }

  for (const extra of profile.academic?.extracurriculars ?? []) {
    const haystack = `${extra.name} ${extra.description ?? ''}`.toLowerCase()
    if (haystack.includes(needle)) {
      pushHit({
        id: `extra-${extra.id}`,
        title: extra.name,
        category: 'Ekstrakurikuler',
        to: '/#kurikulum',
      })
    }
  }

  for (const leader of profile.employee?.leadership ?? []) {
    const label = leader.name ?? 'Pimpinan Madrasah'
    const haystack = `${label} ${leader.positionName}`.toLowerCase()
    if (haystack.includes(needle)) {
      pushHit({
        id: `lead-${leader.userId}-${leader.positionName}`,
        title: label,
        category: leader.positionName,
        to: '/#profil',
      })
    }
  }

  for (const highlight of profile.editorial.highlights ?? []) {
    const haystack = `${highlight.title} ${highlight.description}`.toLowerCase()
    if (haystack.includes(needle)) {
      pushHit({
        id: `hl-${highlight.title}`,
        title: highlight.title,
        category: 'Program Unggulan',
        to: '/#profil',
      })
    }
  }

  const identity = profile.identity
  if (identity) {
    const identityText =
      `${identity.name} ${identity.address ?? ''} ${identity.nsm ?? ''} ${identity.npsn ?? ''} ${identity.email ?? ''} ${identity.phone ?? ''}`.toLowerCase()
    if (identityText.includes(needle)) {
      pushHit({
        id: 'identity-contact',
        title: identity.name,
        category: identity.address ?? 'Identitas & Kontak Madrasah',
        to: '/#kontak',
      })
    }
  }

  return hits.slice(0, 8)
}
