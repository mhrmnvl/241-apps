import { academicClient, unwrap } from '@/shared/api/clients'
import type { AcademicSetting, AcademicSettingSavePayload } from '../types'

export const academicSettingApi = {
  getAcademicSetting: (): Promise<AcademicSetting> =>
    unwrap<AcademicSetting>(academicClient.GET('/academic-settings')),

  updateAcademicSetting: (
    body: AcademicSettingSavePayload,
  ): Promise<AcademicSetting> =>
    unwrap<AcademicSetting>(
      academicClient.PATCH('/academic-settings', { body }),
    ),
}
