import { toInstant } from '@/features/exam-shared/instant'
import {
  categoryOf,
  typesFor,
  type ExamCategory,
  type ExamType,
} from '@/features/exam-shared/examType'
import type {
  ActivityCreatePayload,
  ActivityTokenMode,
  DeliveryMode,
  EventOption,
  OfflineKind,
  PackageOption,
  PresetName,
} from '../types'

export interface ActivityFormValues {
  gradeId: string
  classroomIds: string[]
  packageId?: string
  deliveryMode: string
  offlineKind?: string
  maxScore?: number
  autoStatus: boolean
  subjectId: string
  type: string
  eventId?: string
  presetName: string
  tokenMode?: string
  startDate: string
  startTime: string
  endDate: string
  endTime: string
  durationMinutes: number
}

export function resolveAvailableTypes(options: {
  category?: ExamCategory
  isAdmin: boolean
  canManageEvents: boolean
  events: EventOption[]
}): ExamType[] {
  const midtermActive = options.events.some((event) => event.type === 'MIDTERM')
  if (options.category) {
    return typesFor(
      options.category,
      options.isAdmin,
      midtermActive,
      options.canManageEvents,
    )
  }
  return [
    ...typesFor(
      'NON_EXAM',
      options.isAdmin,
      midtermActive,
      options.canManageEvents,
    ),
    ...typesFor(
      'EXAM',
      options.isAdmin,
      midtermActive,
      options.canManageEvents,
    ),
  ]
}

export function buildActivityCreatePayload(
  semesterId: string,
  form: ActivityFormValues,
  chosenPackage: PackageOption | null,
): ActivityCreatePayload {
  const exam = categoryOf(form.type as ExamType) === 'EXAM'
  const offline = form.deliveryMode === 'OFFLINE'
  return {
    semesterId,
    ...(exam && form.eventId ? { eventId: form.eventId } : {}),
    gradeId: form.gradeId,
    subjectId: chosenPackage?.subjectId ?? form.subjectId,
    ...(chosenPackage !== null ? { packageId: chosenPackage.id } : {}),
    deliveryMode: form.deliveryMode as DeliveryMode,
    offlineKind: offline ? (form.offlineKind as OfflineKind) : null,
    maxScore: offline ? (form.maxScore ?? 100) : 100,
    autoStatus: form.autoStatus,
    type: form.type as ExamType,
    classroomIds: [...form.classroomIds],
    presetName: (exam ? form.type : form.presetName) as PresetName,
    tokenMode: (offline
      ? 'STATIC'
      : exam
        ? 'ROTATING'
        : form.tokenMode) as ActivityTokenMode,
    startsAt: toInstant(form.startDate, form.startTime),
    endsAt: toInstant(form.endDate, form.endTime),
    durationMinutes: form.durationMinutes,
  }
}
