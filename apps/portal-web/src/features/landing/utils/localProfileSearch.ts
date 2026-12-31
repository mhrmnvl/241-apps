import { STAMPS } from '@/features/explore/data/stamps'
import {
  LANDING_SECTIONS,
  sectionHref,
  stampHref,
} from '../data/landingSections'
import type { LocalSearchHit, PublicSchoolProfile } from '../types'
import { subjectGroupLabel } from './subjectGroupLabel'
import { visionContent } from './visionContent'

const SERVED_PARTS = ['kabar', 'ppdb', 'perpustakaan']

export function searchLocalProfile(
  profile: PublicSchoolProfile | null | undefined,
  rawQuery: string,
  filledParts: readonly string[] = [],
): LocalSearchHit[] {
  const needle = rawQuery.trim().toLowerCase()
  if (!needle) return []

  const hits: LocalSearchHit[] = []
  const seen = new Set<string>()
  const pushHit = (hit: LocalSearchHit) => {
    if (seen.has(hit.id)) return
    seen.add(hit.id)
    hits.push(hit)
  }

  const hasStructure = !!profile?.editorial.structure?.roles?.length

  const hasTimetable = !!profile?.academic?.timetable?.length
  const isHidden = (id: string) =>
    (SERVED_PARTS.includes(id) && !filledParts.includes(id)) ||
    (['jadwal', 'besok'].includes(id) && !hasTimetable) ||
    (id === 'prestasi' && !profile?.academic?.achievements?.length) ||
    (id === 'struktur' && !hasStructure) ||
    (id === 'visi-misi' && !visionContent(profile?.editorial.about).length) ||
    (id === 'video' && !profile?.editorial.video)

  for (const { id, label, path, words = '' } of LANDING_SECTIONS) {
    if (isHidden(id)) continue
    if (`${label}, ${words}`.toLowerCase().includes(needle)) {
      pushHit({
        id: `section-${id}`,
        title: label,
        category: path === '/' ? 'Bagian beranda' : 'Bagian situs',
        to: sectionHref(id),
      })
    }
  }

  for (const { id, label, task } of STAMPS) {
    if (`${label} ${task}`.toLowerCase().includes(needle)) {
      pushHit({
        id: `explore-${id}`,
        title: task,
        category: 'Ruang jelajah',
        to: stampHref(id),
      })
    }
  }

  if (!profile) return hits.slice(0, 8)

  for (const grade of profile.academic?.grades ?? []) {
    for (const group of grade.subjectGroups) {
      const groupLabel = subjectGroupLabel(group)
      for (const subject of group.subjects) {
        const haystack =
          `${subject.name} ${grade.name} ${groupLabel}`.toLowerCase()
        if (haystack.includes(needle)) {
          pushHit({
            id: `subj-${grade.id}-${subject.name}`,
            title: subject.name,
            category: `${grade.name} · ${groupLabel}`,
            to: sectionHref('kurikulum'),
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
        to: sectionHref('ekskul'),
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
        to: sectionHref('guru'),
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
        to: sectionHref('profil'),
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
        to: sectionHref('kontak'),
      })
    }
  }

  return hits.slice(0, 8)
}
