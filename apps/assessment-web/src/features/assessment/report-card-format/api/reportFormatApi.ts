import { assessmentClient, unwrap } from '@/shared/api/clients'
import type {
  ReportCardFormatSettingsDto,
  ReportCardPrintDataDto,
  ReportCardPrintPart,
  SaveReportCardFormatSettingsRequest,
} from '../types'

export const reportFormatApi = {
  getSettings: (): Promise<ReportCardFormatSettingsDto> =>
    unwrap(assessmentClient.GET('/report-card-formats/settings')),

  saveSettings: (
    payload: SaveReportCardFormatSettingsRequest,
  ): Promise<ReportCardFormatSettingsDto> =>
    unwrap(
      assessmentClient.PUT('/report-card-formats/settings', {
        body: payload,
      }),
    ),

  getClassData: (
    classroomId: string,
    semesterId?: string,
    part?: ReportCardPrintPart,
  ): Promise<ReportCardPrintDataDto> =>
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
    part?: ReportCardPrintPart,
  ): Promise<ReportCardPrintDataDto> =>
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
