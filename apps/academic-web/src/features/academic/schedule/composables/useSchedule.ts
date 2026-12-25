import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute } from 'vue-router'
import { toast } from 'vue-sonner'
import { useAuthSession, useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { lessonApi } from '@/features/academic/lesson'
import type { ScheduleItem } from '@/features/academic/lesson'
import { timeSlotApi } from '@/features/academic/time-slot'
import type { TimeSlot } from '@/features/academic/time-slot'
import { buildScheduleSheet } from '../logic/scheduleSheet'
import { toScheduleLesson } from '../logic/toScheduleLesson'
import { WEEK_DAYS } from '@/features/academic/time-slot'
import type {
  ScheduleClassroom,
  ScheduleLesson,
  ScheduleLessonMap,
  ScheduleTimeSlot,
} from '../types'

function mapTimeSlots(slots: TimeSlot[]): ScheduleTimeSlot[] {
  return slots.map((ts) => ({
    id: ts.id,
    name: ts.name,
    startTime: ts.startTime,
    endTime: ts.endTime,
    order: ts.order,
    type: ts.type.code,
    isLesson: ts.type.isLesson,
    typeName: ts.type.name,
    days: ts.type.days,
  }))
}

function fallbackSlotsFromSchedules(rows: ScheduleItem[]): ScheduleTimeSlot[] {
  const map = new Map<string, ScheduleTimeSlot>()
  for (const row of rows) {
    if (!map.has(row.timeSlot.id)) {
      map.set(row.timeSlot.id, {
        id: row.timeSlot.id,
        name: row.timeSlot.name,
        startTime: row.timeSlot.startTime,
        endTime: row.timeSlot.endTime,
        order: row.timeSlot.order,
        isLesson: true,
      })
    }
  }
  return [...map.values()]
}

export function useSchedule() {
  const route = useRoute()
  const { user } = useAuthSession()
  const { can } = useRoleGuard()

  const classrooms = ref<ScheduleClassroom[]>([])
  const timeSlots = ref<ScheduleTimeSlot[]>([])
  const lessons = ref<ScheduleLesson[]>([])
  const selectedClassroomId = ref('')
  const isLoadingClassrooms = ref(false)
  const isLoadingSchedule = ref(false)
  const showingOwnSchedule = ref(false)
  const loadError = ref<string | null>(null)

  const hasOwnSchedule = computed(() => can('schedules.read-own'))
  const canBrowse = computed(
    () => can('schedules.read') && can('classrooms.read'),
  )
  const selectedClassroom = computed(() =>
    classrooms.value.find((c) => c.id === selectedClassroomId.value),
  )

  const lessonMap = computed<ScheduleLessonMap>(() => {
    const map: ScheduleLessonMap = {}
    for (const lesson of lessons.value) {
      if (lesson.timeSlotId) {
        const slotBucket =
          map[lesson.timeSlotId] ?? (map[lesson.timeSlotId] = {})
        slotBucket[lesson.day] = lesson
      }
    }
    return map
  })

  const sortedTimeSlots = computed(() =>
    [...timeSlots.value].sort((a, b) => (a.order ?? 0) - (b.order ?? 0)),
  )

  const scheduleSheet = computed(() =>
    buildScheduleSheet({
      title: showingOwnSchedule.value ? 'Jadwal Mengajar' : 'Jadwal Pelajaran',
      subtitle: showingOwnSchedule.value
        ? (user.value?.name ?? '')
        : `Kelas ${selectedClassroom.value?.code ?? ''}`.trim(),
      days: WEEK_DAYS,
      timeSlots: sortedTimeSlots.value,
      lessonMap: lessonMap.value,
      isPersonal: showingOwnSchedule.value,
    }),
  )

  const breadcrumbs = computed(() => [
    { title: 'Lihat Jadwal', href: '/schedule' },
    ...(selectedClassroom.value
      ? [{ title: selectedClassroom.value.code, href: '#' }]
      : []),
    ...(showingOwnSchedule.value ? [{ title: 'Jadwal Saya', href: '#' }] : []),
  ])

  async function loadTimeSlots(fallbackRows: ScheduleItem[]) {
    if (can('time-slots.read')) {
      const slots = await timeSlotApi.list()
      if (slots.length > 0) {
        timeSlots.value = mapTimeSlots(slots)
        return
      }
    }
    timeSlots.value = fallbackSlotsFromSchedules(fallbackRows)
  }

  async function fetchMySchedule() {
    isLoadingSchedule.value = true
    loadError.value = null
    lessons.value = []
    timeSlots.value = []
    try {
      const mine = await lessonApi.getMySchedules()
      const combined = [...mine.teaching, ...mine.classroom]
      await loadTimeSlots(combined)
      lessons.value = combined.map(toScheduleLesson)
    } catch (error: unknown) {
      loadError.value = readServiceError(error, 'Gagal memuat jadwal Anda.')
    } finally {
      isLoadingSchedule.value = false
    }
  }

  async function fetchClassroomSchedule(classroomId: string) {
    if (!classroomId) return
    showingOwnSchedule.value = false
    isLoadingSchedule.value = true
    loadError.value = null
    lessons.value = []
    timeSlots.value = []
    try {
      const rows = await lessonApi.listByClassroom(classroomId)
      await loadTimeSlots(rows)
      lessons.value = rows.map(toScheduleLesson)
    } catch (error: unknown) {
      loadError.value = readServiceError(
        error,
        'Gagal memuat jadwal pelajaran.',
      )
    } finally {
      isLoadingSchedule.value = false
    }
  }

  async function fetchClassrooms() {
    isLoadingClassrooms.value = true
    try {
      classrooms.value = await classroomApi.list({ isActive: true })
      const queryId =
        typeof route.query.classroomId === 'string'
          ? route.query.classroomId
          : ''
      if (queryId) {
        selectedClassroomId.value = queryId
        await fetchClassroomSchedule(queryId)
      }
    } catch (error: unknown) {
      const message = readServiceError(error, 'Gagal memuat daftar kelas.')
      if (showingOwnSchedule.value) toast.error(message)
      else loadError.value = message
    } finally {
      isLoadingClassrooms.value = false
    }
  }

  async function showMySchedule() {
    showingOwnSchedule.value = true
    await fetchMySchedule()
  }

  async function init() {
    loadError.value = null
    showingOwnSchedule.value = false
    if (hasOwnSchedule.value) {
      await showMySchedule()
      showingOwnSchedule.value =
        lessons.value.length > 0 || Boolean(loadError.value) || !canBrowse.value
    }
    if (canBrowse.value) await fetchClassrooms()
  }

  async function onClassroomChange(val: string) {
    if (!val) return
    selectedClassroomId.value = val
    await fetchClassroomSchedule(val)
  }

  return {
    classrooms,
    timeSlots,
    lessons,
    selectedClassroomId,
    isLoadingClassrooms,
    isLoadingSchedule,
    loadError,
    isPersonal: computed(() => showingOwnSchedule.value),
    canBrowse,
    user,
    WEEK_DAYS,
    selectedClassroom,
    lessonMap,
    sortedTimeSlots,
    scheduleSheet,
    breadcrumbs,
    init,
    showMySchedule,
    onClassroomChange,
  }
}
