import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { parseAttachmentFilename } from '@/features/assessment/rdm'
import {
  assessmentClient,
  ServiceRequestError,
  unwrap,
} from '@/shared/api/clients'
import type { PersisClassStatusDto, PersisReportSettingDto } from '../types'

async function download(
  path:
    | '/persis-reports/classrooms/{classroomId}/roster'
    | '/persis-reports/classrooms/{classroomId}/filled',
  classroomId: string,
  fallbackName: string,
): Promise<void> {
  const { data, error, response } = await assessmentClient.GET(path, {
    params: { path: { classroomId } },
    parseAs: 'blob',
  })
  if (!response.ok || !(data instanceof Blob)) {
    throw new ServiceRequestError(response.status, error ?? {})
  }
  downloadBlob(
    data,
    parseAttachmentFilename(
      response.headers.get('content-disposition'),
      fallbackName,
    ),
  )
}

export const persisReportApi = {
  getSetting: (): Promise<PersisReportSettingDto> =>
    unwrap(assessmentClient.GET('/persis-reports/setting')),

  updateSetting: (
    body: PersisReportSettingDto,
  ): Promise<PersisReportSettingDto> =>
    unwrap(assessmentClient.PUT('/persis-reports/setting', { body })),

  getStatus: (classroomId: string): Promise<PersisClassStatusDto> =>
    unwrap(
      assessmentClient.GET('/persis-reports/classrooms/{classroomId}/status', {
        params: { path: { classroomId } },
      }),
    ),

  uploadPackage: (
    classroomId: string,
    file: File,
  ): Promise<PersisClassStatusDto> =>
    unwrap(
      assessmentClient.POST(
        '/persis-reports/classrooms/{classroomId}/package',
        {
          params: { path: { classroomId } },
          ...uploadFormData(file),
        },
      ),
    ),

  downloadRoster: (classroomId: string) =>
    download(
      '/persis-reports/classrooms/{classroomId}/roster',
      classroomId,
      'Daftar_Siswa.xlsx',
    ),

  downloadFilled: (classroomId: string) =>
    download(
      '/persis-reports/classrooms/{classroomId}/filled',
      classroomId,
      'Rapor_Digital.zip',
    ),
}
