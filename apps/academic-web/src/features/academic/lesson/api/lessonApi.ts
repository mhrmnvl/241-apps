import { academicClient, unwrap } from '@/shared/api/clients'
import type { Day } from '@/features/academic/time-slot'
import type {
  BatchScheduleLesson,
  BatchScheduleResult,
  MySchedules,
  ScheduleItem,
} from '../types'

export const lessonApi = {
  getMySchedules: (): Promise<MySchedules> =>
    unwrap<MySchedules>(academicClient.GET('/schedules/me')),

  listByClassroom: (
    classroomId: string,
    semesterId?: string,
  ): Promise<ScheduleItem[]> =>
    unwrap<ScheduleItem[]>(
      academicClient.GET('/schedules/by-classroom/{classroomId}', {
        params: { path: { classroomId }, query: { semesterId } },
      }),
    ),

  upsertClassroomBatch: (
    classroomId: string,
    day: Day,
    lessons: BatchScheduleLesson[],
    semesterId?: string,
  ): Promise<BatchScheduleResult> =>
    unwrap<BatchScheduleResult>(
      academicClient.PUT('/schedules/by-classroom/{classroomId}/batch', {
        params: { path: { classroomId } },
        body: { day, lessons, semesterId },
      }),
    ),
}
