import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/academic/classroom'
import { teachingAssignmentApi } from '@/features/academic/teaching-assignment'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { timeSlotApi, WEEK_DAYS } from '@/features/academic/time-slot'
import type { Day } from '@/features/academic/time-slot'
import { lessonApi } from '../api/lessonApi'
import { isLessonSlot, toEditorTimeSlot, lessonSubjects } from '../types'
import type {
  BatchScheduleLesson,
  LessonClassItem,
  LessonEditorSubject,
  LessonEditorTimeSlot,
  ScheduleTableRow,
} from '../types'

function toMinutes(isoOrTime?: string): number {
  if (!isoOrTime) return 9999
  const parsed = new Date(isoOrTime)
  if (!Number.isNaN(parsed.getTime())) {
    return parsed.getUTCHours() * 60 + parsed.getUTCMinutes()
  }
  const parts = isoOrTime.slice(0, 5).split(':').map(Number)
  return (parts[0] ?? 0) * 60 + (parts[1] ?? 0)
}

function emptyScheduleRecord(): Record<Day, BatchScheduleLesson[]> {
  return {
    MONDAY: [],
    TUESDAY: [],
    WEDNESDAY: [],
    THURSDAY: [],
    FRIDAY: [],
    SATURDAY: [],
  }
}

export function useLessonEditor(classroomId: string) {
  const { can } = useRoleGuard()
  const classroomInfo = ref<LessonClassItem | null>(null)
  const allOrderedSlots = ref<LessonEditorTimeSlot[]>([])
  const subjects = ref<LessonEditorSubject[]>([])
  const loading = ref(true)
  const loadFailed = ref(false)
  const isSaving = ref<Partial<Record<Day, boolean>>>({})
  const schedule = ref(emptyScheduleRecord())
  const savedSchedule = ref(emptyScheduleRecord())

  const lessonSlots = computed(() => allOrderedSlots.value.filter(isLessonSlot))
  const hasChanges = computed(
    () =>
      JSON.stringify(schedule.value) !== JSON.stringify(savedSchedule.value),
  )

  async function fetchData() {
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
              teachingAssignmentApi.listPage({ classroomId, page, limit }),
            )
          : Promise.resolve([]),
        can('schedules.read')
          ? lessonApi.listByClassroom(classroomId)
          : Promise.resolve([]),
      ])

      classroomInfo.value = classroom
      allOrderedSlots.value = rawSlots
        .map(toEditorTimeSlot)
        .sort((a, b) => a.order - b.order)
      subjects.value = lessonSubjects(classroomId, assignments, schedules)
      const fresh = emptyScheduleRecord()
      for (const item of schedules) {
        const { subjectId, id } = item.teachingAssignment
        if (item.timeSlotId && subjectId) {
          fresh[item.day].push({
            timeSlotId: item.timeSlotId,
            teachingAssignmentId: id,
            subjectId,
          })
        }
      }
      for (const day of WEEK_DAYS) {
        fresh[day.value].sort((a, b) => {
          const orderA =
            allOrderedSlots.value.find((s) => s.id === a.timeSlotId)?.order ?? 0
          const orderB =
            allOrderedSlots.value.find((s) => s.id === b.timeSlotId)?.order ?? 0
          return orderA - orderB
        })
      }
      savedSchedule.value = fresh
      schedule.value = structuredClone(fresh)
    } catch {
      loadFailed.value = true
    } finally {
      loading.value = false
    }
  }

  function getAvailableLessonSlotsForDay(day: Day): LessonEditorTimeSlot[] {
    return lessonSlots.value.filter(
      (slot) => slot.days.length === 0 || slot.days.includes(day),
    )
  }

  function buildTableRows(day: Day): ScheduleTableRow[] {
    const locked = allOrderedSlots.value.filter((slot) => !isLessonSlot(slot))
    const editable = schedule.value[day]
    const rows: ScheduleTableRow[] = []

    for (const slot of locked) {
      if (slot.days.length > 0 && !slot.days.includes(day)) continue
      if (slot.typeCode === 'CEREMONY' && day !== 'MONDAY') continue
      rows.push({ kind: 'locked', slot })
    }
    editable.forEach((_, idx) => rows.push({ kind: 'editable', rowIndex: idx }))

    rows.sort((a, b) => {
      const startA =
        a.kind === 'locked'
          ? toMinutes(a.slot.startTime)
          : toMinutes(
              allOrderedSlots.value.find(
                (s) => s.id === editable[a.rowIndex]?.timeSlotId,
              )?.startTime,
            )
      const startB =
        b.kind === 'locked'
          ? toMinutes(b.slot.startTime)
          : toMinutes(
              allOrderedSlots.value.find(
                (s) => s.id === editable[b.rowIndex]?.timeSlotId,
              )?.startTime,
            )
      return startA - startB
    })
    return rows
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
      await lessonApi.upsertClassroomBatch(classroomId, day, lessonRows)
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
    buildTableRows,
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
