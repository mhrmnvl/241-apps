import type { LessonSlot } from '../types'

export function currentLesson(lessons: LessonSlot[], clock: string): number {
  return lessons.findIndex(
    ({ startTime, endTime }) => startTime <= clock && clock < endTime,
  )
}
