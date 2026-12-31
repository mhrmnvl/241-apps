import type { StoryKind } from './types'

export const STORY_KIND_LABELS: Record<StoryKind, string> = {
  STUDENT: 'Siswa',
  PARENT: 'Orang tua',
  ALUMNI: 'Alumni',
}

export const STORY_KINDS = [
  'STUDENT',
  'PARENT',
  'ALUMNI',
] as const satisfies readonly StoryKind[]

export const STORY_KIND_OPTIONS = STORY_KINDS.map((value) => ({
  value,
  label: STORY_KIND_LABELS[value],
}))
