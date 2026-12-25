import type { ExamSchedule, SchedulePhase } from '../types'

export const schedulePhase = (
  schedule: Pick<ExamSchedule, 'lifecycle' | 'status'>,
): SchedulePhase =>
  schedule.status === 'CANCELLED' ? 'CANCELLED' : schedule.lifecycle
