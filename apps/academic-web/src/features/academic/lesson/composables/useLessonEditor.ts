import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import type { Ref } from 'vue'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { useAcademicPeriod } from '@/features/academic/shared/useAcademicPeriod'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { teachingAssignmentApi } from '@/features/academic/teaching-assignment'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { timeSlotApi, WEEK_DAYS } from '@/features/academic/time-slot'
import type { Day } from '@/features/academic/time-slot'
import { lessonApi } from '../api/lessonApi'
import {
  isLessonSlot,
  toEditorTimeSlot,
  lessonSubjects,
  dayRows,
  weeklySchedule,
} from '../types'
import type {
  BatchScheduleLesson,
  LessonClassItem,
  LessonEditorSubject,
  LessonEditorTimeSlot,
} from '../types'

export function useLessonEditor(classId: Ref<string>) {
  const { can } = useRoleGuard()
  const period = useAcademicPeriod()
  const canEdit = computed(() => {
    const term = period.semester.value
    if (!period.canRead.value || term?.isActive) return true
    return Boolean(term?.startDate && term.startDate > todayWib())
  })
  let version = 0
  const classroomInfo = ref<LessonClassItem | null>(null)
  const allOrderedSlots = ref<LessonEditorTimeSlot[]>([])
  const subjects = ref<LessonEditorSubject[]>([])
  const loading = ref(true)
  const loadFailed = ref(false)
  const isSaving = ref<Partial<Record<Day, boolean>>>({})
  const schedule = ref(weeklySchedule())
  const savedSchedule = ref(weeklySchedule())

  const lessonSlots = computed(() => allOrderedSlots.value.filter(isLessonSlot))
  const hasChanges = computed(
    () =>
      JSON.stringify(schedule.value) !== JSON.stringify(savedSchedule.value),
  )

  async function fetchData() {
    const request = ++version
    const classroomId = classId.value
    const semesterId = period.semesterId.value
    loading.value = true
    loadFailed.value = false
    try {
      const [classroom, rawSlots, assignments, schedules] = await Promise.all([
        can('classrooms.read')
          ? classroomApi.getById(classroomId)
          : Promise.resolve(null),
        can('time-slots.read') ? timeSlotApi.list() : Promise.resolve([]),
        can('teaching-assignments.read')
          ? fetchAllPages((page, limit) =>
              teachingAssignmentApi.listPage({
                classroomId,
                semesterId,
                page,
                limit,
              }),
            )
          : Promise.resolve([]),
        can('schedules.read')
          ? lessonApi.listByClassroom(classroomId, semesterId)
          : Promise.resolve([]),
      ])

      if (request !== version) return
      classroomInfo.value = classroom
      allOrderedSlots.value = rawSlots
        .map(toEditorTimeSlot)
        .sort((a, b) => a.order - b.order)
      subjects.value = lessonSubjects(
        classroomId,
        assignments,
        schedules,
        semesterId,
      )
      const fresh = weeklySchedule(schedules, allOrderedSlots.value)
      savedSchedule.value = fresh
      schedule.value = structuredClone(fresh)
    } catch {
      if (request === version) loadFailed.value = true
    } finally {
      if (request === version) loading.value = false
    }
  }

  watch(
    [classId, period.semesterId, period.ready],
    () => {
      if (period.ready.value) void fetchData()
    },
    { immediate: true },
  )

  function getAvailableLessonSlotsForDay(day: Day): LessonEditorTimeSlot[] {
    return lessonSlots.value.filter(
      (slot) => slot.days.length === 0 || slot.days.includes(day),
    )
  }

  function canAddRow(day: Day): boolean {
    const used = new Set(schedule.value[day].map((r) => r.timeSlotId))
    return getAvailableLessonSlotsForDay(day).some((slot) => !used.has(slot.id))
  }

  function addRow(day: Day) {
    const used = new Set(schedule.value[day].map((r) => r.timeSlotId))
    const nextSlot = getAvailableLessonSlotsForDay(day).find(
      (slot) => !used.has(slot.id),
    )
    const timeSlotId = nextSlot?.id ?? ''
    schedule.value[day].push({ timeSlotId, subjectId: '' })
  }

  function fillAllSlots(day: Day) {
    schedule.value[day] = getAvailableLessonSlotsForDay(day).map(({ id }) => ({
      timeSlotId: id,
      subjectId: '',
    }))
  }

  function updateRow(
    day: Day,
    index: number,
    patch: Partial<BatchScheduleLesson>,
  ) {
    const row = schedule.value[day][index]
    if (row) schedule.value[day][index] = { ...row, ...patch }
  }

  async function saveDay(day: Day): Promise<boolean> {
    if (
      !canEdit.value ||
      loading.value ||
      loadFailed.value ||
      isSaving.value[day]
    )
      return false
    const request = version
    const rows = [...schedule.value[day]]
    if (rows.some((r) => !r.timeSlotId || !r.subjectId)) {
      toast.error('Pastikan semua kolom Jam dan Mata Pelajaran telah terisi.')
      return false
    }
    const missing = subjects.value.find(
      (s) =>
        !s.assigned &&
        rows.some((r) => r.teachingAssignmentId === s.assignmentId),
    )
    if (missing) {
      toast.error(`Periksa guru ${missing.name} di Penugasan Mengajar.`)
      return false
    }
    isSaving.value[day] = true
    try {
      const lessonRows = rows.filter((r) => {
        const slot = allOrderedSlots.value.find((s) => s.id === r.timeSlotId)
        return slot ? isLessonSlot(slot) : true
      })
      await lessonApi.upsertClassroomBatch(
        classId.value,
        day,
        lessonRows,
        period.semesterId.value,
      )
      if (request !== version) return false
      savedSchedule.value[day] = rows
      toast.success('Jadwal berhasil disimpan.')
      return true
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menyimpan jadwal.'))
      return false
    } finally {
      isSaving.value[day] = false
    }
  }

  return {
    period,
    canEdit,
    classroomInfo,
    subjects,
    schedule,
    loading,
    loadFailed,
    isSaving,
    hasChanges,
    days: WEEK_DAYS,
    fetchData,
    getAvailableLessonSlotsForDay,
    buildTableRows: (day: Day) =>
      dayRows(day, allOrderedSlots.value, schedule.value[day]),
    canAddRow,
    addRow,
    fillAllSlots,
    removeRow(day: Day, index: number) {
      schedule.value[day].splice(index, 1)
    },
    updateRow,
    saveDay,
  }
}
