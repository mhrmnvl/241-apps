import type {
  PublicSchoolProfile,
  SchoolIdentitySnapshot,
  SchoolProfileHeroSlide,
} from '../types'

export function admissionUrl(hostname: string): string {
  const prefix = hostname.startsWith('dev-') ? 'dev-' : ''
  return `https://${prefix}admission.mts241alikhlash.sch.id`
}

export const ADMISSION_URL = admissionUrl(window.location.hostname)
export const DEFAULT_MEDIA_BASE = '/portal/public/media'

export const BUILT_IN_HERO_PATHS = [
  '/hero/baiat.webp',
  '/hero/tahfidz.webp',
  '/hero/mabit-rg.webp',
  '/hero/mabit-ug.webp',
  '/hero/rapat-orangtua.webp',
  '/hero/inhouse-training.webp',
  '/hero/rapat-evaluasi.webp',
] as const

const ROUTE_KEY_ALIASES: Record<string, string> = {
  '/berita': '/news',
  '/artikel': '/articles',
  '/pengumuman': '/announcements',
  '/galeri': '/gallery',
}

export function normalizePublicHref(href: string, isExternal: boolean): string {
  if (isExternal) return safeActionUrl(href, '/')
  return ROUTE_KEY_ALIASES[href] ?? href
}

export function resolveMediaUrl(
  fileId: string | null | undefined,
  mediaUrlBase = DEFAULT_MEDIA_BASE,
  mediaUrls?: Record<string, string>,
): string | null {
  if (!fileId) return null
  if (mediaUrls !== undefined) {
    return mediaUrls[fileId] ?? null
  }
  if (!mediaUrlBase) return null
  const cleanBase = mediaUrlBase.replace(/\/+$/, '')
  return `${cleanBase}/${fileId}`
}

export function resolveSlideImageUrl(
  slide: Pick<SchoolProfileHeroSlide, 'fileId' | 'builtInSrc'>,
  mediaUrlBase = DEFAULT_MEDIA_BASE,
  mediaUrls?: Record<string, string>,
): string {
  if (slide.fileId) {
    return (
      resolveMediaUrl(slide.fileId, mediaUrlBase, mediaUrls) ??
      slide.builtInSrc ??
      '/hero/baiat.webp'
    )
  }
  return slide.builtInSrc ?? '/hero/baiat.webp'
}

export function safeActionUrl(
  value: string | null | undefined,
  fallback = ADMISSION_URL,
): string {
  const trimmed = value?.trim() ?? ''
  if (!trimmed || /[\r\n\t\\]/.test(trimmed)) return fallback
  if (trimmed.startsWith('/')) {
    return trimmed.startsWith('//') ? fallback : trimmed
  }
  try {
    const parsed = new URL(trimmed)
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
      ? parsed.toString()
      : fallback
  } catch {
    return fallback
  }
}

export function safeWebsiteUrl(raw: string | null | undefined): string | null {
  const trimmed = raw?.trim() ?? ''
  if (!trimmed || /[\r\n\t\\]/.test(trimmed)) return null
  try {
    const parsed = new URL(trimmed)
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
      ? parsed.toString()
      : null
  } catch {
    return null
  }
}

export function postPublicPath(
  type: 'BERITA' | 'ARTIKEL' | 'PENGUMUMAN',
  slug: string,
): string {
  if (type === 'ARTIKEL') return `/articles/${slug}`
  if (type === 'PENGUMUMAN') return `/announcements/${slug}`
  return `/news/${slug}`
}

export function formatIdentityAddress(
  identity: SchoolIdentitySnapshot | null | undefined,
): string {
  if (!identity) return ''
  const direct = identity.address?.trim()
  if (direct) return direct

  const parts = identity.addressParts
  if (!parts) return ''

  const rtRw = [
    parts.rt ? `RT ${parts.rt}` : '',
    parts.rw ? `RW ${parts.rw}` : '',
  ]
    .filter(Boolean)
    .join('/')

  return [
    parts.street,
    rtRw,
    parts.village,
    parts.district,
    parts.city,
    parts.province,
    parts.postalCode,
  ]
    .map((segment) => segment.trim())
    .filter(Boolean)
    .join(', ')
}

export function buildSocialUrl(
  baseUrl: string,
  username: string,
): string | null {
  const cleanUser = username.trim().replace(/^@+/, '')
  if (!cleanUser) return null
  const cleanBase = baseUrl.trim()
  if (!cleanBase) return null
  const candidate = cleanBase.endsWith('/')
    ? `${cleanBase}${encodeURIComponent(cleanUser)}`
    : `${cleanBase}/${encodeURIComponent(cleanUser)}`
  try {
    const parsed = new URL(candidate)
    return parsed.protocol === 'http:' || parsed.protocol === 'https:'
      ? parsed.toString()
      : null
  } catch {
    return null
  }
}

export function buildGravityPills(profile: PublicSchoolProfile): string[] {
  const configured = profile.editorial.gravityPills ?? []
  if (configured.length > 0) {
    return configured
  }

  const pills: string[] = []
  const pushUnique = (label: string | null | undefined) => {
    const trimmed = label?.trim()
    if (!trimmed || pills.includes(trimmed)) return
    pills.push(trimmed)
  }

  if (profile.academic?.primaryCurriculumName) {
    pushUnique(profile.academic.primaryCurriculumName)
  }
  if (profile.student && profile.student.activeStudentCount > 0) {
    pushUnique(`${profile.student.activeStudentCount} Santri Aktif`)
  }
  if (profile.academic && profile.academic.subjectCount > 0) {
    pushUnique(`${profile.academic.subjectCount} Mata Pelajaran`)
  }
  if (profile.academic && profile.academic.classroomCount > 0) {
    pushUnique(`${profile.academic.classroomCount} Rombel`)
  }
  if (profile.employee && profile.employee.teacherCount > 0) {
    pushUnique(`${profile.employee.teacherCount} Guru Pendidik`)
  }
  if (profile.academic && profile.academic.extracurriculars.length > 0) {
    pushUnique(`${profile.academic.extracurriculars.length} Ekstrakurikuler`)
    for (const extra of profile.academic.extracurriculars.slice(0, 2)) {
      pushUnique(extra.name)
    }
  }
  if (profile.editorial.about.accreditation?.grade) {
    pushUnique(`Akreditasi ${profile.editorial.about.accreditation.grade}`)
  }
  for (const slide of profile.editorial.hero.slides) {
    if (pills.length >= 10) break
    pushUnique(slide.title)
  }

  return pills.slice(0, 12)
}
