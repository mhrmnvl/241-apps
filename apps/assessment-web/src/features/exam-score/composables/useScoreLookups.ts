import { computed, ref, watch, type Ref } from 'vue'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { classroomApi } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { studentApi } from '@/features/lookup/student'
import { subjectApi } from '@/features/lookup/subject'
import { examScoreQueryKeys } from '../queryKeys'
import type { ExamScoreGroup, ExamScoreOption } from '../types'
import {
  buildAdjustmentScope,
  buildClassroomOptions,
  buildGradeLabelMap,
  buildGradeOptions,
  buildPeriodOptions,
  buildSubjectOptions,
  periodKeyOf,
} from './scoreFilterOptions'
import { queryKeys } from '@/shared/queryKeys'

function pick(target: Ref<string>, options: ExamScoreOption[]) {
  const first = options[0]
  if (options.length === 1 && first) target.value = first.value
  else if (!options.some((o) => o.value === target.value)) target.value = ''
}

export function useScoreLookups(
  semesterId: Ref<string>,
  groups: Ref<ExamScoreGroup[]>,
  search: Ref<string>,
) {
  const { can } = useRoleGuard()
  const canSemesters = computed(() => can('semesters.read'))
  const canClassrooms = computed(() => can('classrooms.read'))
  const canSubjects = computed(() => can('subjects.read'))
  const canStudents = computed(() => can('students.read'))
  const hasLimitedLookups = computed(
    () =>
      !canSemesters.value ||
      !canClassrooms.value ||
      !canSubjects.value ||
      !canStudents.value,
  )

  const periodKey = ref('')
  const gradeId = ref('')
  const classroomId = ref('')
  const subjectId = ref('')

  const semestersQuery = useQuery({
    queryKey: queryKeys.examScoreLookupsSemesters,
    queryFn: () => semesterApi.listAll(),
    enabled: canSemesters,
  })
  watch(
    () => semestersQuery.data.value,
    (list) => {
      if (!list || semesterId.value) return
      const chosen = findActive(list)
      if (chosen) semesterId.value = chosen.id
    },
    { immediate: true },
  )

  const classroomsQuery = useQuery({
    queryKey: examScoreQueryKeys.classrooms,
    queryFn: () => classroomApi.listAll(),
    enabled: canClassrooms,
  })
  const subjectsQuery = useQuery({
    queryKey: examScoreQueryKeys.subjects,
    queryFn: () => subjectApi.listAll(),
    enabled: canSubjects,
  })

  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  const subjects = computed(() => subjectsQuery.data.value ?? [])
  const subjectById = computed(
    () => new Map(subjects.value.map((s) => [s.id, s.name])),
  )
  const classroomById = computed(
    () => new Map(classrooms.value.map((c) => [c.id, c])),
  )
  const gradeLabelById = computed(() => buildGradeLabelMap(classrooms.value))

  const periodOptions = computed(() => buildPeriodOptions(groups.value))
  const inPeriod = computed(() =>
    groups.value.filter((row) => periodKeyOf(row) === periodKey.value),
  )
  const gradeOptions = computed(() =>
    buildGradeOptions(
      inPeriod.value,
      gradeLabelById.value,
      classroomById.value,
    ),
  )
  const inGrade = computed(() =>
    inPeriod.value.filter((row) => row.gradeId === gradeId.value),
  )
  const classroomOptions = computed(() =>
    buildClassroomOptions(inGrade.value, classroomById.value),
  )
  const inClassroom = computed(() =>
    inGrade.value.filter((row) => row.classroomId === classroomId.value),
  )
  const subjectOptions = computed(() =>
    buildSubjectOptions(inClassroom.value, subjectById.value),
  )

  watch(periodOptions, (options) => pick(periodKey, options), {
    immediate: true,
  })
  watch(gradeOptions, (options) => pick(gradeId, options), { immediate: true })
  watch(classroomOptions, (options) => pick(classroomId, options), {
    immediate: true,
  })
  watch(subjectOptions, (options) => pick(subjectId, options), {
    immediate: true,
  })

  const termIdForRoster = computed(
    () => semesterId.value || inClassroom.value[0]?.semesterId || '',
  )
  const rosterQuery = useQuery({
    queryKey: computed(() =>
      examScoreQueryKeys.roster(classroomId.value, termIdForRoster.value),
    ),
    queryFn: () =>
      studentApi.listAll({
        classroomId: classroomId.value,
        semesterId: termIdForRoster.value,
      }),
    enabled: computed(
      () =>
        canStudents.value &&
        classroomId.value.length > 0 &&
        termIdForRoster.value.length > 0,
    ),
  })
  const roster = computed(() => rosterQuery.data.value ?? [])
  const nisnByStudent = computed(
    () => new Map(roster.value.map((student) => [student.id, student.nisn])),
  )

  const isSelectionComplete = computed(
    () =>
      periodKey.value !== '' &&
      gradeId.value !== '' &&
      classroomId.value !== '' &&
      subjectId.value !== '',
  )
  const selectedGroup = computed(
    () =>
      inClassroom.value.find((group) => group.subjectId === subjectId.value) ??
      null,
  )
  const adjustmentScope = computed(() =>
    selectedGroup.value ? buildAdjustmentScope(selectedGroup.value) : null,
  )
  const activeFiltersCount = computed(
    () =>
      [
        periodKey.value,
        gradeId.value,
        classroomId.value,
        subjectId.value,
      ].filter(Boolean).length,
  )
  const emptyMessage = computed(() => {
    if (canSemesters.value && !semesterId.value)
      return 'Pilih tahun ajaran dan semester terlebih dahulu.'
    if (groups.value.length === 0)
      return 'Belum ada nilai ujian yang terkirim untuk semester ini.'
    if (!isSelectionComplete.value)
      return 'Pilih periode, tingkat, kelas, dan mata pelajaran terlebih dahulu.'
    return search.value.trim()
      ? 'Tidak ada siswa yang cocok dengan pencarian.'
      : 'Belum ada nilai untuk pilihan ini.'
  })

  function resetFilters() {
    periodKey.value = ''
    gradeId.value = ''
    classroomId.value = ''
    subjectId.value = ''
  }

  return {
    canSemesters,
    hasLimitedLookups,
    periodKey,
    gradeId,
    classroomId,
    subjectId,
    periodOptions,
    gradeOptions,
    classroomOptions,
    subjectOptions,
    selectedGroup,
    roster,
    nisnByStudent,
    adjustmentScope,
    activeFiltersCount,
    emptyMessage,
    resetFilters,
  }
}
