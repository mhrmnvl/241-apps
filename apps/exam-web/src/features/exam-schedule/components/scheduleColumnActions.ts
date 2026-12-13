import type { Component } from 'vue'
import { Ban, KeyRound, UserRoundPlus, Users } from '@lucide/vue'
import type { ExamSchedule } from '../types'
import { schedulePhase } from '../utils/schedulePhase'

interface ScheduleActionItem {
  label: string
  icon: Component
  destructive?: boolean
  onClick: () => void
}

export interface ScheduleColumnOptions {
  subjectName?: (schedule: ExamSchedule) => string
  canUpdate: boolean
  canCancel: boolean
  canAccessCode: boolean
  canSessions: boolean
  canMakeup?: boolean
  canParticipants?: boolean
  now: () => Date
  onEdit: (schedule: ExamSchedule) => void
  onCancel: (schedule: ExamSchedule) => void
  onAccessCode: (schedule: ExamSchedule) => void
  onSessions: (schedule: ExamSchedule) => void
  onMakeup?: (schedule: ExamSchedule) => void
  onParticipants?: (schedule: ExamSchedule) => void
}

export function scheduleActions(
  schedule: ExamSchedule,
  options: ScheduleColumnOptions,
  now: Date,
) {
  const current = schedulePhase(schedule, now)
  const canChange = current === 'UPCOMING' || current === 'RUNNING'
  const items: ScheduleActionItem[] = []
  if (canChange && options.canAccessCode) {
    items.push({
      label: 'Token',
      icon: KeyRound,
      onClick: () => options.onAccessCode(schedule),
    })
  }
  if ((schedule.hasSessions || current === 'RUNNING') && options.canSessions) {
    items.push({
      label: 'Sesi',
      icon: Users,
      onClick: () => options.onSessions(schedule),
    })
  }
  if (current === 'UPCOMING' && options.canCancel && !schedule.hasSessions) {
    items.push({
      label: 'Batalkan',
      icon: Ban,
      destructive: true,
      onClick: () => options.onCancel(schedule),
    })
  }
  if (
    schedule.kind === 'REGULAR' &&
    schedule.status === 'SCHEDULED' &&
    schedule.deliveryMode === 'ONLINE' &&
    schedule.packageId != null &&
    options.canMakeup
  ) {
    items.push({
      label: 'Susulan',
      icon: UserRoundPlus,
      onClick: () => options.onMakeup?.(schedule),
    })
  }
  if (
    schedule.kind === 'MAKEUP' &&
    schedule.status === 'SCHEDULED' &&
    options.canParticipants
  ) {
    items.push({
      label: 'Peserta',
      icon: Users,
      onClick: () => options.onParticipants?.(schedule),
    })
  }
  return { canEdit: canChange && options.canUpdate, items }
}

export const scheduleHasActions = (
  schedule: ExamSchedule,
  options: ScheduleColumnOptions,
): boolean => {
  const { canEdit, items } = scheduleActions(schedule, options, options.now())
  return canEdit || items.length > 0
}
