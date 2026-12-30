import type { Lesson } from '../data/sampleTimetable'

export function currentLesson(lessons: Lesson[], clock: string): number {
  const now = clock.replace(':', '.')
  return lessons.findIndex(({ start, end }) => start <= now && now < end)
}
