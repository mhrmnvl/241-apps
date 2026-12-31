import type { Surah } from '../data/shortSurahs'

export interface VerseRange {
  name: string
  from: number
  to: number
}

export function splitVerses(surahs: Surah[], perDay: number): VerseRange[][] {
  const days: VerseRange[][] = []
  let today: VerseRange[] = []
  let left = perDay
  for (const { name, verses } of surahs) {
    let from = 1
    while (from <= verses) {
      const to = Math.min(verses, from + left - 1)
      today.push({ name, from, to })
      left -= to - from + 1
      from = to + 1
      if (left === 0) {
        days.push(today)
        today = []
        left = perDay
      }
    }
  }
  if (today.length > 0) days.push(today)
  return days
}
