import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { extractAcademicError } from '@/shared/api/errorMessage'
import { extractHHMM, formatIndonesianDate } from '@/shared/time'
import { academicInfoApi } from '../api/academicInfoApi'
import type { ScheduleItem } from '../api/academicInfoApi'

const DAY_ENTRIES = [
  { api: 'SUNDAY', label: 'Minggu' },
  { api: 'MONDAY', label: 'Senin' },
  { api: 'TUESDAY', label: 'Selasa' },
  { api: 'WEDNESDAY', label: 'Rabu' },
  { api: 'THURSDAY', label: 'Kamis' },
  { api: 'FRIDAY', label: "Jum'at" },
  { api: 'SATURDAY', label: 'Sabtu' },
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

function toLocalYYYYMMDD(date: Date): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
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

  const now = new Date()
  const todayEntry = DAY_ENTRIES[now.getDay()] ?? DAY_ENTRIES[0]
  const todayIso = toLocalYYYYMMDD(now)

  const schedulesQuery = useQuery({
    queryKey: ['academic', 'info', 'my-schedules'],
    queryFn: () => academicInfoApi.getMySchedules(),
    enabled: canReadOwnSchedules,
  })

  const timeSlotsQuery = useQuery({
    queryKey: ['academic', 'info', 'time-slots'],
    queryFn: () => academicInfoApi.getTimeSlots(),
    enabled: canReadTimeSlots,
  })

  const calendarsQuery = useQuery({
    queryKey: ['academic', 'info', 'calendars'],
    queryFn: () => academicInfoApi.getCalendars(),
  })

  const todayLabel = computed(() => todayEntry.label)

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
        if (schedule.day !== todayEntry.api) return false
        if (nonLessonSlotIds.has(schedule.timeSlotId)) return false
        if (seen.has(schedule.id)) return false
        seen.add(schedule.id)
        return true
      })
      .sort((a, b) => {
        const orderDiff = a.schedule.timeSlot.order - b.schedule.timeSlot.order
        if (orderDiff !== 0) return orderDiff
        return extractHHMM(a.schedule.timeSlot.startTime).localeCompare(
          extractHHMM(b.schedule.timeSlot.startTime),
        )
      })
      .map(({ schedule, source }) => ({
        id: schedule.id,
        timeSlotId: schedule.timeSlotId,
        startTime:
          extractHHMM(schedule.timeSlot.startTime) ||
          schedule.timeSlot.startTime,
        endTime:
          extractHHMM(schedule.timeSlot.endTime) || schedule.timeSlot.endTime,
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
        return extractHHMM(a.startTime).localeCompare(extractHHMM(b.startTime))
      })
      .slice(0, 5)
      .map((event) => ({
        id: event.id,
        title: event.title,
        description: event.description ?? null,
        startDate: event.startDate.slice(0, 10),
        endDate: event.endDate.slice(0, 10),
        startTime: extractHHMM(event.startTime),
        endTime: extractHHMM(event.endTime),
        dateLabel: formatIndonesianDate(event.startDate, 'weekday'),
        endDateLabel: formatIndonesianDate(event.endDate, 'weekday'),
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
      ? extractAcademicError(
          schedulesQuery.error.value,
          'Gagal memuat jadwal hari ini.',
        )
      : null,
  )

  const eventsError = computed(() =>
    calendarsQuery.isError.value
      ? extractAcademicError(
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
