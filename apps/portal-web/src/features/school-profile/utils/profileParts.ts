import type { SchoolProfileFormValues, SchoolProfileTab } from '../types'

export interface ProfilePart {
  id: SchoolProfileTab
  label: string
  paths: string[]
  isFilled: (values: SchoolProfileFormValues) => boolean
}

export interface ProfilePage {
  id: string
  label: string
  parts: ProfilePart[]
}

export const PROFILE_PAGES: ProfilePage[] = [
  {
    id: 'home',
    label: 'Beranda',
    parts: [
      {
        id: 'hero',
        label: 'Hero & Foto',
        paths: ['hero'],
        isFilled: ({ hero }) => hero.headline !== '' && hero.slides.length > 0,
      },
      {
        id: 'pillars',
        label: 'Tiga gerbang',
        paths: ['pillars'],
        isFilled: ({ pillars }) => pillars.length > 0,
      },
    ],
  },
  {
    id: 'about',
    label: 'Profil',
    parts: [
      {
        id: 'about',
        label: 'Sambutan & Tentang',
        paths: ['about.principal', 'about.history', 'about.serviceHours'],
        isFilled: ({ about }) =>
          about.principalGreetingBody !== '' ||
          about.history !== '' ||
          about.serviceHours !== '',
      },
      {
        id: 'vision',
        label: 'Visi & Misi',
        paths: ['about.vision', 'about.missions'],
        isFilled: ({ about }) =>
          about.vision !== '' || about.missions.length > 0,
      },
      {
        id: 'accreditation',
        label: 'Akreditasi & Program',
        paths: ['about.accreditation', 'highlights', 'gravityPills'],
        isFilled: ({ about, highlights, gravityPills }) =>
          about.accreditation.grade !== '' ||
          highlights.length > 0 ||
          gravityPills.length > 0,
      },
      {
        id: 'graduates',
        label: 'Setelah lulus',
        paths: ['graduates'],
        isFilled: ({ graduates }) => graduates.length > 0,
      },
      {
        id: 'milestones',
        label: 'Perjalanan',
        paths: ['milestones'],
        isFilled: ({ milestones }) => milestones.length > 0,
      },
      {
        id: 'structure',
        label: 'Struktur',
        paths: ['structure'],
        isFilled: ({ structure }) => structure.roles.length > 0,
      },
      {
        id: 'facilities',
        label: 'Fasilitas',
        paths: ['facilities'],
        isFilled: ({ facilities }) => facilities.length > 0,
      },
      {
        id: 'video',
        label: 'Video profil',
        paths: ['video'],
        isFilled: ({ video }) => video.address !== '',
      },
    ],
  },
  {
    id: 'students',
    label: 'Siswa',
    parts: [
      {
        id: 'uniforms',
        label: 'Seragam',
        paths: ['uniforms'],
        isFilled: ({ uniforms }) =>
          uniforms.some((outfit) => outfit !== 'NONE'),
      },
    ],
  },
  {
    id: 'activities',
    label: 'Kegiatan',
    parts: [
      {
        id: 'dayActivities',
        label: 'Sehari di madrasah',
        paths: ['dayActivities'],
        isFilled: ({ dayActivities }) => dayActivities.length > 0,
      },
      {
        id: 'organizations',
        label: 'Wadah',
        paths: ['organizations'],
        isFilled: ({ organizations }) => organizations.length > 0,
      },
    ],
  },
  {
    id: 'services',
    label: 'Layanan',
    parts: [
      {
        id: 'letters',
        label: 'Surat',
        paths: ['letters'],
        isFilled: ({ letters }) => letters.length > 0,
      },
      {
        id: 'downloads',
        label: 'Unduhan',
        paths: ['downloads'],
        isFilled: ({ downloads }) => downloads.length > 0,
      },
      {
        id: 'supportWays',
        label: 'Dukung madrasah',
        paths: ['supportWays'],
        isFilled: ({ supportWays }) => supportWays.length > 0,
      },
      {
        id: 'safetyGuides',
        label: 'Aman di madrasah',
        paths: ['safetyGuides'],
        isFilled: ({ safetyGuides: { victim, witness, parent } }) =>
          [victim, witness, parent].some((steps) => steps.trim() !== ''),
      },
    ],
  },
  {
    id: 'admission',
    label: 'Info PPDB',
    parts: [
      {
        id: 'visit',
        label: 'Kunjungan',
        paths: ['visit'],
        isFilled: ({ visit }) => visit.days.length > 0,
      },
    ],
  },
]

export function pageOfPart(id: SchoolProfileTab): string {
  return (
    PROFILE_PAGES.find(({ parts }) => parts.some((part) => part.id === id))
      ?.id ?? id
  )
}

export function tabForErrorPath(path: string): SchoolProfileTab {
  return (
    PROFILE_PAGES.flatMap(({ parts }) => parts).find(({ paths }) =>
      paths.some((start) => path.startsWith(start)),
    )?.id ?? 'about'
  )
}
