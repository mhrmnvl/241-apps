import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { ADMISSION_TYPE_LABELS } from '../shared/constants'
import type { ApplicationReviewDto } from './types'

export function applicationSubtitle(
  application: Pick<
    ApplicationReviewDto,
    'registrationNumber' | 'wave' | 'admissionType' | 'targetGradeLevel'
  >,
): string {
  return [
    application.registrationNumber,
    application.wave?.name,
    application.admissionType &&
      ADMISSION_TYPE_LABELS[application.admissionType],
    application.targetGradeLevel &&
      `Tingkat ${gradeText(String(application.targetGradeLevel))}`,
  ]
    .filter(Boolean)
    .join(' · ')
}
