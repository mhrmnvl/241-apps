import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useAcademicSetting } from '@/features/academic/academic-setting'
import { useAcademicYears } from '@/features/academic/academic-year'
import { semesterApi } from '../api/semesterApi'
import { derivePromotionYears } from '../logic/derivePromotionYears'
import {
  areDecisionsReadyToExecute,
  buildPromotionPayload,
  buildPromotionPreviewRows,
  filterDecisionsForClass,
  summarizePromotionDecisions,
} from '../logic/promotionDecisions'
import { selectableTargetYears } from '../logic/selectableTargetYears'
import type { PromotionStudentDecision } from '../types'
import { usePromotionMutations } from './usePromotionMutations'

export function usePromotionWorkflow() {
  const { can } = useRoleGuard()
  const {
    academicYears,
    isError: isYearsError,
    refetch: refetchYears,
  } = useAcademicYears()
  const { defaultPassingScore } = useAcademicSetting()

  const canReadClassrooms = computed(() => can('classrooms.read'))
  const canCopyClassrooms = computed(() => can('classrooms.create'))

  const sourceAcademicYearId = ref('')
  const targetAcademicYearId = ref('')
  const isChoosingYears = ref(false)
  const selectedClass = ref('')
  const tableRevision = ref(0)
  const studentDecisions = ref<PromotionStudentDecision[]>([])

  const derived = computed(() => derivePromotionYears(academicYears.value))
  const availableTargetYears = computed(() =>
    selectableTargetYears(academicYears.value, sourceAcademicYearId.value),
  )
  const selectedSourceYear = computed(
    () =>
      academicYears.value.find(
        (year) => year.id === sourceAcademicYearId.value,
      ) ?? null,
  )
  const selectedTargetYear = computed(
    () =>
      academicYears.value.find(
        (year) => year.id === targetAcademicYearId.value,
      ) ?? null,
  )

  let hasInitializedYears = false
  watch(
    derived,
    (next) => {
      if (hasInitializedYears || !next.source) return
      hasInitializedYears = true
      sourceAcademicYearId.value = next.source.id
      targetAcademicYearId.value = next.target?.id ?? ''
    },
    { immediate: true },
  )

  watch(sourceAcademicYearId, () => {
    const stillOffered = availableTargetYears.value.some(
      (year) => year.id === targetAcademicYearId.value,
    )
    if (!stillOffered) targetAcademicYearId.value = ''
  })

  const hasYearPair = computed(
    () =>
      Boolean(sourceAcademicYearId.value) &&
      Boolean(targetAcademicYearId.value),
  )

  const recommendationsQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'promotion-recommendations',
      sourceAcademicYearId.value,
      targetAcademicYearId.value,
    ]),
    queryFn: () =>
      semesterApi.recommendPromotions({
        sourceAcademicYearId: sourceAcademicYearId.value,
        targetAcademicYearId: targetAcademicYearId.value,
      }),
    enabled: hasYearPair,
  })

  const recommendationsError = computed(() => {
    if (isYearsError.value) return 'Daftar tahun ajaran gagal dimuat.'
    return recommendationsQuery.error.value
      ? readServiceError(
          recommendationsQuery.error.value,
          'Gagal memuat rekomendasi kenaikan kelas.',
        )
      : null
  })

  const targetClassroomsQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'promotion-classrooms',
      targetAcademicYearId.value,
    ]),
    queryFn: () =>
      semesterApi.listClassroomsByAcademicYear(targetAcademicYearId.value),
    enabled: computed(
      () => canReadClassrooms.value && Boolean(targetAcademicYearId.value),
    ),
  })

  const recommendations = computed(
    () => recommendationsQuery.data.value?.items ?? [],
  )
  const excludedGraduatingCount = computed(
    () => recommendationsQuery.data.value?.excludedGraduatingCount ?? 0,
  )
  const targetClassrooms = computed(
    () => targetClassroomsQuery.data.value ?? [],
  )
  const isLoadingRecommendations = computed(
    () => recommendationsQuery.isFetching.value && hasYearPair.value,
  )
  const studentsWithoutTargetCount = computed(
    () => recommendations.value.filter((rec) => !rec.targetClassroomId).length,
  )

  const decisionsForSelectedClass = computed(() =>
    filterDecisionsForClass(
      recommendations.value,
      studentDecisions.value,
      selectedClass.value,
    ),
  )
  const summaryStats = computed(() =>
    summarizePromotionDecisions(decisionsForSelectedClass.value),
  )
  const previewRows = computed(() =>
    buildPromotionPreviewRows(
      decisionsForSelectedClass.value,
      recommendations.value,
      targetClassrooms.value,
    ),
  )

  const mutations = usePromotionMutations({
    sourceAcademicYearId,
    targetAcademicYearId,
    hasYearPair,
    canCopyClassrooms,
    buildPayload: () =>
      buildPromotionPayload(
        sourceAcademicYearId.value,
        targetAcademicYearId.value,
        decisionsForSelectedClass.value,
      ),
  })

  const canExecute = computed(
    () =>
      hasYearPair.value &&
      !isLoadingRecommendations.value &&
      !mutations.isPromoting.value &&
      Boolean(selectedClass.value) &&
      areDecisionsReadyToExecute(decisionsForSelectedClass.value),
  )

  return {
    academicYears,
    availableTargetYears,
    sourceAcademicYearId,
    targetAcademicYearId,
    selectedSourceYear,
    selectedTargetYear,
    isChoosingYears,
    selectedClass,
    defaultPassingScore,
    recommendations,
    recommendationsError,
    refetchRecommendations: () =>
      isYearsError.value ? refetchYears() : recommendationsQuery.refetch(),
    excludedGraduatingCount,
    targetClassrooms,
    studentsWithoutTargetCount,
    canCopyClassrooms,
    isLoadingRecommendations,
    summaryStats,
    canExecute,
    previewRows,
    ...mutations,
    tableRevision,
    handleDone: () => {
      selectedClass.value = ''
      studentDecisions.value = []
      tableRevision.value++
      mutations.handleDone()
    },
    onDecisionsUpdate: (decisions: PromotionStudentDecision[]) => {
      studentDecisions.value = decisions
    },
  }
}
