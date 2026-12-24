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

  listByClassroom: (classroomId: string): Promise<ScheduleItem[]> =>
    unwrap<ScheduleItem[]>(
      academicClient.GET('/schedules/by-classroom/{classroomId}', {
        params: { path: { classroomId } },
      }),
    ),

  upsertClassroomBatch: (
    classroomId: string,
    day: Day,
    lessons: BatchScheduleLesson[],
  ): Promise<BatchScheduleResult> =>
    unwrap<BatchScheduleResult>(
      academicClient.PUT('/schedules/by-classroom/{classroomId}/batch', {
        params: { path: { classroomId } },
        body: { day, lessons },
      }),
    ),
}
