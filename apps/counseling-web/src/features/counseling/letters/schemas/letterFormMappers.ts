import { formatWeekdayId, normalizeTimeHm } from '@/shared/format'
import type {
  CreateLetterInput,
  DispensationSubjectDraft,
  LetterDetail,
  LetterDetails,
  LetterType,
  UpdateLetterInput,
} from '../types'
import type { LetterFormValues } from './letterSchema'

function emptyToNull(raw: string): string | null {
  const trimmed = raw.trim()
  return trimmed.length > 0 ? trimmed : null
}

function buildLetterDetails(form: LetterFormValues): LetterDetails {
  const type: LetterType = form.letterType
  if (type === 'PARENT_SUMMONS') {
    const meetingDate = form.meetingDate.trim()
    return {
      type,
      meetingDate,
      meetingDay:
        emptyToNull(formatWeekdayId(meetingDate)) ??
        emptyToNull(form.meetingDay),
      meetingTime: form.meetingTime.trim(),
      meetingPlace: form.meetingPlace.trim(),
      purpose: form.purpose.trim(),
    }
  }
  if (type === 'WARNING_LETTER') {
    return {
      type,
      warningLevel: form.warningLevel,
      ethicsArticle: form.ethicsArticle.trim(),
      ethicsDescription: form.ethicsDescription.trim(),
      escalationNote: emptyToNull(form.escalationNote),
    }
  }
  if (type === 'STATEMENT_LETTER') {
    return {
      type,
      ethicsArticle: form.ethicsArticle.trim(),
      ethicsDescription: form.ethicsDescription.trim(),
      commitments: form.commitments.map((c) => c.trim()).filter(Boolean),
      consequenceNote: emptyToNull(form.consequenceNote),
    }
  }
  if (type === 'DISPENSATION') {
    return {
      type,
      activityName: form.activityName.trim(),
      startDate: form.startDate.trim(),
      endDate: form.endDate.trim(),
      startTime: emptyToNull(form.startTime),
      endTime: emptyToNull(form.endTime),
      reason: form.reason.trim(),
      roleInActivity: emptyToNull(form.roleInActivity),
    }
  }
  return {
    type: 'ATTENDANCE_NOTICE',
    periodLabel: form.periodLabel.trim(),
    academicYearLabel: form.academicYearLabel.trim(),
    attendancePercent: form.attendancePercent,
    sickDays: form.sickDays,
    excusedDays: form.excusedDays,
    absentDays: form.absentDays,
  }
}

function buildSubjectsInput(form: LetterFormValues) {
  if (form.letterType !== 'DISPENSATION') return undefined
  return form.subjects.map((item: DispensationSubjectDraft, idx: number) => ({
    studentId: form.subjectKind === 'STUDENT' ? item.studentId.trim() : null,
    name:
      form.subjectKind === 'EXTERNAL_PERSON'
        ? item.name.trim()
        : emptyToNull(item.name),
    classOrRole: emptyToNull(item.classOrRole),
    institution: emptyToNull(item.institution),
    sortOrder: idx,
  }))
}

function buildSharedFields(form: LetterFormValues) {
  const isDispensation = form.letterType === 'DISPENSATION'
  return {
    semesterId: emptyToNull(form.semesterId),
    academicYearLabel: emptyToNull(form.academicYearLabel),
    letterDate: form.letterDate.trim(),
    subject: form.subject.trim(),
    subjectKind: isDispensation ? form.subjectKind : ('STUDENT' as const),
    subjects: buildSubjectsInput(form),
    recipientName: emptyToNull(form.recipientName),
    recipientAddress: emptyToNull(form.recipientAddress),
    parentName: emptyToNull(form.parentName),
    birthPlaceDate: emptyToNull(form.birthPlaceDate),
    details: buildLetterDetails(form),
    bodyText: form.bodyText.trim(),
    incidentId: emptyToNull(form.incidentId),
    caseId: emptyToNull(form.caseId),
    activityId: emptyToNull(form.activityId),
    primarySignerId: emptyToNull(form.primarySignerId),
    secondarySignerId: emptyToNull(form.secondarySignerId),
    includeStudentSignature: form.includeStudentSignature,
    includeParentSignature: form.includeParentSignature,
    useDigitalSignature: form.useDigitalSignature,
    useDigitalStamp: form.useDigitalStamp,
    notes: emptyToNull(form.notes),
  }
}

export function toCreateLetterInput(form: LetterFormValues): CreateLetterInput {
  return {
    ...buildSharedFields(form),
    letterType: form.letterType,
    city: emptyToNull(form.city),
    attachmentLabel: emptyToNull(form.attachmentLabel),
    studentId:
      form.letterType === 'DISPENSATION' ? null : form.studentId.trim(),
  }
}

export function toUpdateLetterInput(form: LetterFormValues): UpdateLetterInput {
  const trimmedCity = form.city.trim()
  return {
    ...buildSharedFields(form),
    ...(trimmedCity ? { city: trimmedCity } : {}),
    attachmentLabel: form.attachmentLabel.trim() || '-',
    studentId:
      form.letterType === 'DISPENSATION' ? undefined : form.studentId.trim(),
  }
}

export function fromLetterDetailToFormValues(
  detail: LetterDetail,
  todayIso: string,
): LetterFormValues {
  const d = detail.details
  const isEthics = d.type === 'WARNING_LETTER' || d.type === 'STATEMENT_LETTER'
  return {
    letterType: detail.letterType,
    semesterId: detail.semesterId ?? '',
    academicYearLabel:
      d.type === 'ATTENDANCE_NOTICE'
        ? d.academicYearLabel
        : (detail.academicYearLabel ?? ''),
    letterDate: detail.letterDate,
    city: detail.city,
    subject: detail.subject,
    attachmentLabel: detail.attachmentLabel,
    subjectKind: detail.subjectKind,
    studentId: detail.studentId ?? '',
    subjects: detail.subjects.map((s) => ({
      studentId: s.studentId ?? '',
      name: s.name,
      classOrRole: s.classOrRole ?? '',
      institution: s.institution ?? '',
    })),
    recipientName: detail.recipientName ?? '',
    recipientAddress: detail.recipientAddress ?? '',
    parentName: detail.parentName ?? '',
    birthPlaceDate: detail.birthPlaceDate ?? '',
    bodyText: detail.bodyText,
    incidentId: detail.incidentId ?? '',
    caseId: detail.caseId ?? '',
    activityId: detail.activityId ?? '',
    primarySignerId: detail.primarySignerId ?? '',
    secondarySignerId: detail.secondarySignerId ?? '',
    includeStudentSignature: detail.includeStudentSignature,
    includeParentSignature: detail.includeParentSignature,
    useDigitalSignature: detail.useDigitalSignature,
    useDigitalStamp: detail.useDigitalStamp,
    notes: detail.notes ?? '',
    meetingDate: d.type === 'PARENT_SUMMONS' ? d.meetingDate : todayIso,
    meetingDay:
      d.type === 'PARENT_SUMMONS'
        ? formatWeekdayId(d.meetingDate) || (d.meetingDay ?? '')
        : formatWeekdayId(todayIso),
    meetingTime:
      d.type === 'PARENT_SUMMONS'
        ? normalizeTimeHm(d.meetingTime) || d.meetingTime
        : '09:00',
    meetingPlace:
      d.type === 'PARENT_SUMMONS' ? d.meetingPlace : 'Ruang BK MTs Persis 241',
    purpose: d.type === 'PARENT_SUMMONS' ? d.purpose : '',
    warningLevel:
      d.type === 'WARNING_LETTER' ? d.warningLevel : (detail.warningLevel ?? 1),
    ethicsArticle: isEthics ? d.ethicsArticle : '',
    ethicsDescription: isEthics ? d.ethicsDescription : '',
    escalationNote: d.type === 'WARNING_LETTER' ? (d.escalationNote ?? '') : '',
    commitments: d.type === 'STATEMENT_LETTER' ? [...d.commitments] : [],
    consequenceNote:
      d.type === 'STATEMENT_LETTER' ? (d.consequenceNote ?? '') : '',
    activityName: d.type === 'DISPENSATION' ? d.activityName : '',
    startDate: d.type === 'DISPENSATION' ? d.startDate : todayIso,
    endDate: d.type === 'DISPENSATION' ? d.endDate : todayIso,
    startTime: d.type === 'DISPENSATION' ? normalizeTimeHm(d.startTime) : '',
    endTime: d.type === 'DISPENSATION' ? normalizeTimeHm(d.endTime) : '',
    reason: d.type === 'DISPENSATION' ? d.reason : '',
    roleInActivity: d.type === 'DISPENSATION' ? (d.roleInActivity ?? '') : '',
    periodLabel: d.type === 'ATTENDANCE_NOTICE' ? d.periodLabel : '',
    attendancePercent:
      d.type === 'ATTENDANCE_NOTICE' ? d.attendancePercent : 100,
    sickDays: d.type === 'ATTENDANCE_NOTICE' ? d.sickDays : 0,
    excusedDays: d.type === 'ATTENDANCE_NOTICE' ? d.excusedDays : 0,
    absentDays: d.type === 'ATTENDANCE_NOTICE' ? d.absentDays : 0,
  }
}
