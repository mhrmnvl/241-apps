import type { ExamEvent } from '@/features/exam-event/types'
import { gradeNumberOf } from '@/features/exam-shared/classroomName'
import { examTypeLabel } from '@/features/exam-shared/examType'
import { NO_PERIOD } from '../components/activityPeriodColumns'
import type { ActivityStatus, ExamActivityRecord } from '../types'

export const ORPHAN_PERIOD: ExamEvent = {
  id: NO_PERIOD,
  name: 'Tanpa periode',
  category: 'EXAM',
  type: 'DAILY',
  status: 'DRAFT',
  semesterId: '',
  startsAt: '',
  endsAt: '',
  lateToleranceMinutes: 0,
  minSubmitMinutes: 0,
}

export const todayInJakarta = (): string =>
  new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Jakarta' }).format(
    new Date(),
  )

const gradeNumber = (name: string | null | undefined): number =>
  gradeNumberOf(name ?? null) ?? Number.MAX_SAFE_INTEGER

export function filterAndSortActivities(
  items: ExamActivityRecord[],
  statusFilter: 'ALL' | ActivityStatus,
  search: string,
): ExamActivityRecord[] {
  const keyword = search.trim().toLocaleLowerCase('id')
  return items
    .filter((item) => {
      if (statusFilter !== 'ALL' && item.status !== statusFilter) return false
      if (!keyword) return true
      return [
        item.subjectName ?? '',
        item.gradeName ?? '',
        item.type ? examTypeLabel(item.type) : '',
      ].some((value) => value.toLocaleLowerCase('id').includes(keyword))
    })
    .sort(
      (left, right) =>
        right.startsAt.localeCompare(left.startsAt) ||
        gradeNumber(left.gradeName) - gradeNumber(right.gradeName) ||
        (left.subjectName ?? '').localeCompare(right.subjectName ?? '', 'id'),
    )
}
