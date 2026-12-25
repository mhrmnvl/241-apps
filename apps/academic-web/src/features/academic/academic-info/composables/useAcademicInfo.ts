import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import {
  formatDate,
  formatTime,
  formatWeekday,
  toTimeInput,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { academicInfoApi } from '../api/academicInfoApi'
import type { ScheduleItem } from '../api/academicInfoApi'
import { queryKeys } from '@/shared/queryKeys'

const API_WEEKDAYS = [
  'SUNDAY',
  'MONDAY',
  'TUESDAY',
  'WEDNESDAY',
  'THURSDAY',
  'FRIDAY',
  'SATURDAY',
] as const

export interface TodayLessonItem {
  id: string
  timeSlotId: string
  startTime: string
  endTime: string
  subjectName: string
  subtitle: string
}

export interface UpcomingCalendarEvent {
  id: string
  title: string
  description: string | null
  startDate: string
  endDate: string
  startTime: string
  endTime: string
  dateLabel: string
  endDateLabel: string
}

function buildLessonSubtitle(
  schedule: ScheduleItem,
  source: 'teaching' | 'classroom',
): string {
  const teacherName =
    schedule.teachingAssignment.employee?.user?.profile.name ?? null
  if (source === 'teaching') {
    const classroomLabel =
      schedule.teachingAssignment.classroom.name ??
      schedule.teachingAssignment.classroom.code
    return teacherName ? `${classroomLabel} · ${teacherName}` : classroomLabel
  }
  return teacherName ?? 'Guru belum diatur'
}

export function useAcademicInfo() {
  const { can } = useRoleGuard()
  const canReadOwnSchedules = computed(() => can('schedules.read-own'))
  const canReadTimeSlots = computed(
    () => canReadOwnSchedules.value && can('time-slots.read'),
  )

  const todayIso = todayWib()
  const todayLabel = formatWeekday(todayIso)
  const todayApi =
    API_WEEKDAYS[WEEKDAY_NAMES.findIndex((name) => name === todayLabel)]

  const schedulesQuery = useQuery({
    queryKey: queryKeys.infoMySchedules,
    queryFn: () => academicInfoApi.getMySchedules(),
    enabled: canReadOwnSchedules,
  })

  const timeSlotsQuery = useQuery({
    queryKey: queryKeys.infoTimeSlots,
    queryFn: () => academicInfoApi.getTimeSlots(),
    enabled: canReadTimeSlots,
  })

  const calendarsQuery = useQuery({
    queryKey: queryKeys.infoCalendars,
    queryFn: () => academicInfoApi.getCalendars(),
  })

  const todayLessons = computed<TodayLessonItem[]>(() => {
    const data = schedulesQuery.data.value
    if (!data) return []

    const nonLessonSlotIds = new Set(
      (timeSlotsQuery.data.value ?? [])
        .filter((slot) => !slot.type.isLesson)
        .map((slot) => slot.id),
    )

    const combined: {
      schedule: ScheduleItem
      source: 'teaching' | 'classroom'
    }[] = [
      ...data.teaching.map((schedule) => ({
        schedule,
        source: 'teaching' as const,
      })),
      ...data.classroom.map((schedule) => ({
        schedule,
        source: 'classroom' as const,
      })),
    ]

    const seen = new Set<string>()
    return combined
      .filter(({ schedule }) => {
        if (schedule.day !== todayApi) return false
        if (nonLessonSlotIds.has(schedule.timeSlotId)) return false
        if (seen.has(schedule.id)) return false
        seen.add(schedule.id)
        return true
      })
      .sort((a, b) => {
        const orderDiff = a.schedule.timeSlot.order - b.schedule.timeSlot.order
        if (orderDiff !== 0) return orderDiff
        return toTimeInput(a.schedule.timeSlot.startTime).localeCompare(
          toTimeInput(b.schedule.timeSlot.startTime),
        )
      })
      .map(({ schedule, source }) => ({
        id: schedule.id,
        timeSlotId: schedule.timeSlotId,
        startTime: formatTime(schedule.timeSlot.startTime),
        endTime: formatTime(schedule.timeSlot.endTime),
        subjectName: schedule.teachingAssignment.subject.name,
        subtitle: buildLessonSubtitle(schedule, source),
      }))
  })

  const upcomingEvents = computed<UpcomingCalendarEvent[]>(() => {
    const items = calendarsQuery.data.value ?? []
    return items
      .filter((event) => event.endDate.slice(0, 10) >= todayIso)
      .sort((a, b) => {
        const dateDiff = a.startDate
          .slice(0, 10)
          .localeCompare(b.startDate.slice(0, 10))
        if (dateDiff !== 0) return dateDiff
        return toTimeInput(a.startTime).localeCompare(toTimeInput(b.startTime))
      })
      .slice(0, 5)
      .map((event) => ({
        id: event.id,
        title: event.title,
        description: event.description ?? null,
        startDate: event.startDate.slice(0, 10),
        endDate: event.endDate.slice(0, 10),
        startTime: event.startTime ? formatTime(event.startTime) : '',
        endTime: event.endTime ? formatTime(event.endTime) : '',
        dateLabel: formatDate(event.startDate, 'weekdayLong'),
        endDateLabel: formatDate(event.endDate, 'weekdayLong'),
      }))
  })

  const isLoadingSchedule = computed(
    () =>
      schedulesQuery.isLoading.value ||
      (canReadTimeSlots.value && timeSlotsQuery.isLoading.value),
  )

  const isLoadingEvents = computed(() => calendarsQuery.isLoading.value)

  const scheduleError = computed(() =>
    schedulesQuery.isError.value
      ? readServiceError(
          schedulesQuery.error.value,
          'Gagal memuat jadwal hari ini.',
        )
      : null,
  )

  const eventsError = computed(() =>
    calendarsQuery.isError.value
      ? readServiceError(
          calendarsQuery.error.value,
          'Gagal memuat kegiatan mendatang.',
        )
      : null,
  )

  async function refetchSchedule() {
    await schedulesQuery.refetch()
  }

  async function refetchEvents() {
    await calendarsQuery.refetch()
  }

  return {
    todayLabel,
    todayLessons,
    upcomingEvents,
    isLoadingSchedule,
    isLoadingEvents,
    scheduleError,
    eventsError,
    refetchSchedule,
    refetchEvents,
  }
}
