import { formatWeekdayId } from '@/shared/format'
import type { LetterFormValues } from './letterSchema'
import type { LetterType } from '../types'
import { getLetterTemplateDefaults } from '../utils/letterTemplates'

const LETTER_TYPES: readonly LetterType[] = [
  'PARENT_SUMMONS',
  'WARNING_LETTER',
  'STATEMENT_LETTER',
  'DISPENSATION',
  'ATTENDANCE_NOTICE',
]

export function resolvePrefillLetterType(
  rawLetterType: string,
  activityId: string,
): LetterType {
  if (activityId.trim()) return 'DISPENSATION'
  return (
    LETTER_TYPES.find((t) => t === rawLetterType.trim()) ?? 'PARENT_SUMMONS'
  )
}

export function createInitialLetterValues(
  todayIso: string,
  prefill: {
    studentId?: string
    incidentId?: string
    caseId?: string
    activityId?: string
    letterType?: LetterType
  } = {},
): LetterFormValues {
  const type = prefill.letterType ?? 'PARENT_SUMMONS'
  const tpl = getLetterTemplateDefaults(type)
  return {
    letterType: type,
    semesterId: '',
    academicYearLabel: '',
    letterDate: todayIso,
    city: '',
    subject: tpl.subject,
    attachmentLabel: tpl.attachmentLabel,
    subjectKind: 'STUDENT',
    studentId: prefill.studentId ?? '',
    subjects: [],
    recipientName: '',
    recipientAddress: '',
    parentName: '',
    birthPlaceDate: '',
    bodyText: tpl.bodyText,
    incidentId: prefill.incidentId ?? '',
    caseId: prefill.caseId ?? '',
    activityId: prefill.activityId ?? '',
    primarySignerId: '',
    secondarySignerId: '',
    includeStudentSignature: type === 'STATEMENT_LETTER',
    includeParentSignature: type === 'STATEMENT_LETTER',
    useDigitalSignature: false,
    useDigitalStamp: false,
    notes: '',
    meetingDate: todayIso,
    meetingDay: formatWeekdayId(todayIso),
    meetingTime: '09:00',
    meetingPlace: 'Ruang BK MTs Persis 241',
    purpose: 'Koordinasi pembinaan kedisiplinan santri',
    warningLevel: 1,
    ethicsArticle: '',
    ethicsDescription: '',
    escalationNote: '',
    commitments: tpl.commitments,
    consequenceNote:
      'Apabila di kemudian hari melanggar pernyataan ini, santri bersedia menerima sanksi sesuai peraturan madrasah.',
    activityName: '',
    startDate: todayIso,
    endDate: todayIso,
    startTime: '',
    endTime: '',
    reason: '',
    roleInActivity: '',
    periodLabel: '',
    attendancePercent: 100,
    sickDays: 0,
    excusedDays: 0,
    absentDays: 0,
  }
}
