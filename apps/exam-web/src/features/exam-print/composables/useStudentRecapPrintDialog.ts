import { computed, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import type { GradingSchedule } from '@/features/exam-grading/types'
import type {
  RecapDocType,
  RecapPrintConfirmPayload,
} from '../documents/studentScoreRecap'
import {
  gradingSheetService,
  type SessionPerson,
} from '../services/gradingSheetService'
import {
  buildRecapGradeOptions,
  buildRecapSubjectOptions,
  filterRecapByGrade,
  filterRecapBySubject,
  formatRecapSummary,
  toggleStudentSelection,
} from '../utils/studentRecapPrintOptions'

export function useStudentRecapPrintDialog(
  props: {
    open: boolean
    schedules: GradingSchedule[]
    initialGrade?: string
    knownScheduleId?: string
    knownPeople?: SessionPerson[]
    subjectOf: (schedule: GradingSchedule) => string
    printing?: boolean
  },
  onConfirm: (payload: RecapPrintConfirmPayload) => void,
) {
  const docType = ref<RecapDocType>('score')
  const selectedSubject = ref('ALL')
  const selectedGrade = ref('ALL')
  const selectedClassId = ref('ALL')
  const studentScope = ref<'all' | 'selected'>('all')
  const selectedStudentIds = ref<string[]>([])
  const loadedPeopleBySchedule = ref<Record<string, SessionPerson[]>>({})
  const loadingStudents = ref(false)

  watch(
    () => props.open,
    (isOpen) => {
      if (!isOpen) return
      docType.value = 'score'
      selectedSubject.value = 'ALL'
      selectedGrade.value = props.initialGrade ?? 'ALL'
      selectedClassId.value = 'ALL'
      studentScope.value = 'all'
      selectedStudentIds.value = []
    },
    { immediate: true },
  )

  const subjectOptions = computed(() =>
    buildRecapSubjectOptions(props.schedules, props.subjectOf),
  )
  const schedulesAfterSubject = computed(() =>
    filterRecapBySubject(
      props.schedules,
      selectedSubject.value,
      props.subjectOf,
    ),
  )
  const gradeOptions = computed(() =>
    buildRecapGradeOptions(schedulesAfterSubject.value),
  )
  const schedulesAfterGrade = computed(() =>
    filterRecapByGrade(schedulesAfterSubject.value, selectedGrade.value),
  )
  const resolvedSchedules = computed(() =>
    selectedClassId.value === 'ALL'
      ? schedulesAfterGrade.value
      : schedulesAfterGrade.value.filter(
          (schedule) => schedule.id === selectedClassId.value,
        ),
  )
  const singleSchedule = computed<GradingSchedule | null>(() =>
    resolvedSchedules.value.length === 1 ? resolvedSchedules.value[0] : null,
  )

  watch(selectedSubject, () => {
    selectedGrade.value = 'ALL'
    selectedClassId.value = 'ALL'
  })
  watch(selectedGrade, () => {
    selectedClassId.value = 'ALL'
  })
  watch(singleSchedule, () => {
    studentScope.value = 'all'
    selectedStudentIds.value = []
  })

  const activePeople = computed<SessionPerson[]>(() => {
    const target = singleSchedule.value
    if (target === null) return []
    if (
      target.id === props.knownScheduleId &&
      props.knownPeople !== undefined
    ) {
      return props.knownPeople
    }
    return loadedPeopleBySchedule.value[target.id] ?? []
  })

  watch(
    [() => props.open, docType, studentScope, singleSchedule],
    async ([isOpen, nextDocType, scope, target]) => {
      if (
        !isOpen ||
        nextDocType !== 'detail' ||
        scope !== 'selected' ||
        target === null
      ) {
        return
      }
      if (
        target.id === props.knownScheduleId &&
        props.knownPeople !== undefined
      )
        return
      if (loadedPeopleBySchedule.value[target.id] !== undefined) return
      loadingStudents.value = true
      try {
        const rows = await gradingSheetService.loadPeople(target)
        loadedPeopleBySchedule.value = {
          ...loadedPeopleBySchedule.value,
          [target.id]: rows,
        }
      } catch {
        toast.error('Gagal memuat daftar siswa.')
      } finally {
        loadingStudents.value = false
      }
    },
    { immediate: true },
  )

  const totalSessionCount = computed(() =>
    resolvedSchedules.value.reduce(
      (sum, schedule) => sum + schedule.sessions,
      0,
    ),
  )
  const classOptionLabel = (schedule: GradingSchedule): string => {
    const room = schedule.classroomName ?? '-'
    return subjectOptions.value.length > 1
      ? `${props.subjectOf(schedule)} · ${room}`
      : room
  }
  const isStudentChecked = (studentId: string): boolean =>
    selectedStudentIds.value.includes(studentId)

  function toggleStudent(
    studentId: string,
    checked: boolean | 'indeterminate',
  ) {
    selectedStudentIds.value = toggleStudentSelection(
      selectedStudentIds.value,
      studentId,
      checked,
    )
  }

  function selectAllStudents() {
    selectedStudentIds.value = activePeople.value.map(
      (person) => person.studentId,
    )
  }

  function clearStudents() {
    selectedStudentIds.value = []
  }

  const canPickStudents = computed(
    () => docType.value === 'detail' && singleSchedule.value !== null,
  )
  const canSubmit = computed(() => {
    if (resolvedSchedules.value.length === 0) return false
    if (canPickStudents.value && studentScope.value === 'selected') {
      return selectedStudentIds.value.length > 0
    }
    return true
  })
  const summaryText = computed(() =>
    formatRecapSummary({
      scheduleCount: resolvedSchedules.value.length,
      docType: docType.value,
      totalSessionCount: totalSessionCount.value,
      canPickStudents: canPickStudents.value,
      studentScope: studentScope.value,
      selectedStudentCount: selectedStudentIds.value.length,
    }),
  )

  function submit() {
    if (!canSubmit.value || props.printing) return
    onConfirm({
      docType: docType.value,
      schedules: resolvedSchedules.value,
      studentIds:
        canPickStudents.value && studentScope.value === 'selected'
          ? [...selectedStudentIds.value]
          : undefined,
    })
  }

  return {
    docType,
    selectedSubject,
    selectedGrade,
    selectedClassId,
    studentScope,
    selectedStudentIds,
    loadingStudents,
    subjectOptions,
    gradeOptions,
    schedulesAfterGrade,
    activePeople,
    totalSessionCount,
    classOptionLabel,
    isStudentChecked,
    toggleStudent,
    selectAllStudents,
    clearStudents,
    canPickStudents,
    canSubmit,
    summaryText,
    submit,
  }
}
