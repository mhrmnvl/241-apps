import { computed, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { EVERY_CLASSROOM } from '@/features/lookup/teaching-assignment'
import { notifyAssessmentError } from '@/shared/api/errorMessage'
import { loadFailure } from '@/shared/api/loadFailure'
import { finalScoreApi } from '../../final-score/api/finalScoreApi'
import { finalScoreKeys } from '../../final-score/queryKeys'
import { homeroomApi } from '../api/homeroomApi'
import { homeroomKeys } from '../queryKeys'
import {
  toHomeroomStudentInput,
  type HomeroomStudentDto,
  type HomeroomStudentRow,
  type StudentPersonalDataDto,
  type StudentScoreSummary,
  type StudentSubjectScore,
} from '../types'
import { useHomeroomClassroom } from './useHomeroomClassroom'
import { useHomeroomSharedScope } from './useHomeroomSharedScope'

export function useHomeroomData(
  studentId: Ref<string | null>,
  options?: {
    includeScores?: boolean
    includeIdentity?: boolean
    mineOnly?: boolean
    shared?: boolean
  },
) {
  const includeScores = options?.includeScores ?? true
  const includeIdentity = options?.includeIdentity ?? true
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()
  const scope = options?.shared
    ? useHomeroomSharedScope()
    : {
        ...useHomeroomClassroom(
          (semesterId) =>
            homeroomApi.getClassrooms(
              semesterId,
              options?.mineOnly ? { mineOnly: true } : undefined,
            ),
          options?.mineOnly ? 'homeroom-data-mine' : 'homeroom-data',
        ),
        showFilters: computed(() => false),
      }
  const canReadFinalScores = computed(() => can('student-scores.read'))
  const semesterReady = computed(
    () => !scope.canSemesters.value || scope.selectedSemesterId.value !== '',
  )

  const semesterId = computed(() => scope.selectedSemesterId.value || undefined)
  const classroomId = computed(() =>
    scope.selectedClassroomId.value === EVERY_CLASSROOM
      ? null
      : scope.selectedClassroomId.value,
  )

  const classroomKey = computed(
    () => [classroomId.value ?? '', scope.selectedSemesterId.value] as const,
  )

  const classroomOption = computed(() =>
    scope.classroomOptions.value.find((o) => o.id === classroomId.value),
  )

  const dataQuery = useQuery({
    queryKey: computed(() => homeroomKeys.data(...classroomKey.value)),
    queryFn: () =>
      homeroomApi.getData(classroomId.value ?? '', semesterId.value),
    enabled: computed(() => classroomId.value !== null && semesterReady.value),
  })

  const finalQuery = useQuery({
    queryKey: computed(() => finalScoreKeys.classroom(...classroomKey.value)),
    queryFn: () =>
      finalScoreApi.getClassroom(classroomId.value ?? '', semesterId.value),
    enabled: computed(
      () =>
        includeScores &&
        classroomId.value !== null &&
        semesterReady.value &&
        canReadFinalScores.value,
    ),
  })

  const ledgerQuery = useQuery({
    queryKey: computed(() => homeroomKeys.ledger(...classroomKey.value)),
    queryFn: () =>
      homeroomApi.getLedger(classroomId.value ?? '', semesterId.value),
    enabled: computed(
      () => includeScores && classroomId.value !== null && semesterReady.value,
    ),
  })

  const identityQuery = useQuery({
    queryKey: computed(() => homeroomKeys.identity(...classroomKey.value)),
    queryFn: () =>
      homeroomApi.getIdentity(classroomId.value ?? '', semesterId.value),
    enabled: computed(
      () =>
        includeIdentity && classroomId.value !== null && semesterReady.value,
    ),
  })

  const rows = computed<HomeroomStudentRow[]>(() =>
    (dataQuery.data.value?.students ?? []).map((student, index) => ({
      ...student,
      no: index + 1,
      classroomId: classroomId.value ?? '',
      classroomCode: classroomOption.value?.code ?? '',
    })),
  )

  const editing = computed(
    () =>
      rows.value.find((row) => row.enrollmentId === studentId.value) ?? null,
  )

  const personalDataMap = computed(() => {
    const entries: [string, StudentPersonalDataDto][] = []
    for (const student of identityQuery.data.value?.students ?? []) {
      if (student.personalData)
        entries.push([student.enrollmentId, student.personalData])
    }
    return new Map(entries)
  })

  const subjects = computed(() => finalQuery.data.value?.subjects ?? [])
  const ledgerSubjects = computed(() => ledgerQuery.data.value?.subjects ?? [])
  const ledgerStudents = computed(() => ledgerQuery.data.value?.students ?? [])

  const studentScores = computed<StudentSubjectScore[]>(() => {
    const finalOf = new Map(subjects.value.map((s) => [s.subjectId, s]))
    const order =
      ledgerSubjects.value.length > 0
        ? ledgerSubjects.value
        : subjects.value.map((s) => ({
            subjectId: s.subjectId,
            name: s.name,
            group: null,
          }))
    return order.map((subject) => {
      const found = finalOf
        .get(subject.subjectId)
        ?.students.find((s) => s.enrollmentId === studentId.value)
      return {
        subjectId: subject.subjectId,
        name: subject.name,
        group: subject.group ?? null,
        score: found?.score ?? null,
        predicate: found?.predicate ?? null,
        isComplete: found?.isComplete ?? null,
      }
    })
  })

  const studentNisn = computed(
    () =>
      subjects.value
        .flatMap((subject) => subject.students)
        .find((s) => s.enrollmentId === studentId.value)?.studentNisn ?? null,
  )

  const studentSummary = computed<StudentScoreSummary>(() => {
    const found = ledgerStudents.value.find(
      (s) => s.enrollmentId === studentId.value,
    )
    return {
      total: found?.total ?? 0,
      average: found?.average ?? null,
      rank: found?.rank ?? null,
    }
  })

  const isEvenSemester = computed(
    () => dataQuery.data.value?.isEvenSemester ?? false,
  )
  const isLocked = computed(() => dataQuery.data.value?.isLocked ?? false)
  const cocurricularActivityCount = computed(
    () => dataQuery.data.value?.cocurricularActivityCount ?? 0,
  )
  const loading = computed(
    () => classroomId.value !== null && dataQuery.isPending.value,
  )

  const saveMutation = useMutation({
    mutationFn: async (student: HomeroomStudentDto) => {
      const id = classroomId.value
      if (!id) return
      await homeroomApi.saveData(
        id,
        [toHomeroomStudentInput(student)],
        scope.selectedSemesterId.value || undefined,
      )
    },
    onSuccess: async () => {
      toast.success('Data rapor disimpan.')
      await queryClient.invalidateQueries({ queryKey: homeroomKeys.all })
    },
    onError: (err) => notifyAssessmentError(err, 'Gagal menyimpan data rapor.'),
  })

  return {
    ...scope,
    failure: loadFailure(
      scope.failure,
      dataQuery,
      finalQuery,
      ledgerQuery,
      identityQuery,
    ),
    classroomId,
    rows,
    editing,
    personalDataMap,
    studentScores,
    studentNisn,
    studentSummary,
    isEvenSemester,
    isLocked,
    cocurricularActivityCount,
    loading,
    saving: saveMutation.isPending,
    save: (student: HomeroomStudentDto) => saveMutation.mutateAsync(student),
  }
}
