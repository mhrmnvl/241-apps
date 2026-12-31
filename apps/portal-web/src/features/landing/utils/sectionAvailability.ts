import type { PublicSchoolProfile } from '../types'
import { visionContent } from './visionContent'
import { findSection } from '../data/landingSections'

export function isSectionLinkAvailable(
  href: string,
  profile: PublicSchoolProfile | null | undefined,
  served: readonly string[],
): boolean {
  const id = href.split('#')[1]
  return !id || !findSection(id) || isSectionFilled(id, profile, served)
}

export function isSectionFilled(
  id: string,
  profile: PublicSchoolProfile | null | undefined,
  served: readonly string[] = [],
): boolean {
  const editorial = profile?.editorial
  const academic = profile?.academic
  switch (id) {
    case 'kabar':
    case 'ppdb':
    case 'perpustakaan':
    case 'karya':
      return served.includes(id)
    case 'guru':
      return !!profile?.employee?.leadership?.length || served.includes(id)
    case 'cerita':
      return !!editorial?.organizations?.length || served.includes(id)
    case 'perjalanan':
      return !!editorial?.milestones?.length
    case 'sehari':
      return !!editorial?.dayActivities?.length
    case 'ekskul':
      return !!academic?.extracurriculars?.length
    case 'kurikulum':
      return !!academic?.grades.length || !!academic?.extracurriculars.length
    case 'fasilitas':
      return !!editorial?.facilities?.length
    case 'surat':
      return !!editorial?.letters?.length
    case 'lulusan':
      return !!editorial?.graduates?.length
    case 'jadwal':
    case 'besok':
      return !!academic?.timetable?.length
    case 'prestasi':
      return !!academic?.achievements?.length
    case 'struktur':
      return !!editorial?.structure?.roles?.length
    case 'visi-misi':
      return visionContent(editorial?.about).length > 0
    case 'video':
      return !!editorial?.video
    case 'seragam':
      return !!editorial?.uniforms?.length
    case 'keseharian':
    case 'foto':
      return !!editorial?.hero.slides.length
    default:
      return true
  }
}
