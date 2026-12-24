import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  RaporFormatSettingsDto,
  RaporPrintDataDto,
  RaporPrintPart,
  SaveRaporFormatSettingsRequest,
} from '../types'

export const reportFormatApi = {
  getSettings: (): Promise<RaporFormatSettingsDto> =>
    unwrap(assessmentClient.GET('/report-card-formats/settings')),

  saveSettings: (
    payload: SaveRaporFormatSettingsRequest,
  ): Promise<RaporFormatSettingsDto> =>
    unwrap(
      assessmentClient.PUT('/report-card-formats/settings', {
        body: payload,
      }),
    ),

  getClassData: (
    classroomId: string,
    semesterId?: string,
    part?: RaporPrintPart,
  ): Promise<RaporPrintDataDto> =>
    unwrap(
      assessmentClient.GET(
        '/report-card-formats/classrooms/{classroomId}/data',
        {
          params: {
            path: { classroomId },
            query: {
              ...(semesterId ? { semesterId } : {}),
              ...(part ? { part } : {}),
            },
          },
        },
      ),
    ),

  getStudentData: (
    classroomId: string,
    enrollmentId: string,
    semesterId?: string,
    part?: RaporPrintPart,
  ): Promise<RaporPrintDataDto> =>
    unwrap(
      assessmentClient.GET(
        '/report-card-formats/classrooms/{classroomId}/enrollments/{enrollmentId}/data',
        {
          params: {
            path: { classroomId, enrollmentId },
            query: {
              ...(semesterId ? { semesterId } : {}),
              ...(part ? { part } : {}),
            },
          },
        },
      ),
    ),
}
