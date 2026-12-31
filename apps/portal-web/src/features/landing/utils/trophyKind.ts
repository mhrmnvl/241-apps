export type TrophyKind = 'cup' | 'medal' | 'certificate'

export function trophyKind(rank: string | null | undefined): TrophyKind {
  if (!rank || /harapan/i.test(rank)) return 'certificate'
  if (/\b(1|i|umum)\b/i.test(rank)) return 'cup'
  return /\b(2|3|ii|iii)\b/i.test(rank) ? 'medal' : 'certificate'
}
