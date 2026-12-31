import type { WorkKind } from './types'

export const WORK_KIND_LABELS: Record<WorkKind, string> = {
  POEM: 'Puisi',
  CALLIGRAPHY: 'Kaligrafi',
  SHORT_STORY: 'Cerpen',
  SCIENCE_PROJECT: 'Proyek IPA',
  DRAWING: 'Gambar',
  BOOK_REVIEW: 'Resensi',
}

export const WORK_KINDS = [
  'POEM',
  'CALLIGRAPHY',
  'SHORT_STORY',
  'SCIENCE_PROJECT',
  'DRAWING',
  'BOOK_REVIEW',
] as const satisfies readonly WorkKind[]

export const WORK_KIND_OPTIONS = WORK_KINDS.map((value) => ({
  value,
  label: WORK_KIND_LABELS[value],
}))
